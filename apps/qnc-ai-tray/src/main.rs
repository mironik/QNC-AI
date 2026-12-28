//! The QNC AI tray (user 2026-11-16: "traj ima samo postavke i automatsko pokretanje ingesta po
//! poznatim karticama i uvoz iz direktorija, sve drugo više ne treba biti tamo"; the administration
//! of the bases is an administrator's form, as in real ingests). It waits in the tray, one copy,
//! and the system tells it when a disk was put in: a card of a camera QNC knows starts its
//! ingest at once. Where a card's or a folder's ingest writes is the tray's orchestrator's
//! (`qnc-ingest-orchestrator`, chosen in the settings); the order of the steps is the template's.
//! It loads no AI model and writes nothing itself.

#![windows_subsystem = "windows"]

use std::path::Path;
use std::time::{Duration, Instant};

use qnc_card_watch::{CardWatch, Found};
use qnc_dev_diagnostics::{log_line, DiagnosticsStream};
use qnc_tray::{MenuItem, OneCopy, Tray, TrayEvent};
use qnc_wizard_text::{fill, text};

const STATUS: u32 = 1;
const QUIT: u32 = 3;
const ADMIN: u32 = 4;
const PROJECTS: u32 = 12;
const STOP_ALL: u32 = 9;
/// Brings up QNC's desktop.
const OPEN: u32 = 10;
/// The first card of the menu to take out, one line for each.
const EJECT_FIRST: u32 = 100;
/// How often the settings are read and the cards in the readers on the network are looked at (the
/// system tells nothing of those).
const LOOK: Duration = Duration::from_secs(2);
/// How often a missing camera catalog is read again.
const CATALOG_AGAIN: Duration = Duration::from_secs(60);
/// After the system said the disks changed: how often they are looked at again, and for how long (a
/// card told before it can be read). A card that can be read starts at the first look.
const AGAIN: Duration = Duration::from_millis(500);
const FOR: Duration = Duration::from_secs(5);
/// The looks a card that cannot be read gets.
const READ_TRIES: u32 = 10;

fn log(line: String) {
    log_line(DiagnosticsStream::Player, format!("ai-tray {line}"));
}

/// What the menu shows: what runs, the cards put in and the items the user shows.
#[derive(Clone, PartialEq, Default)]
struct Shown {
    running: usize,
    active: usize,
    cards: Vec<(String, String)>,
    items: Vec<qnc_tray_menu::Item>,
    language: String,
}

/// The menu: the items the computer's setting shows (`qnc-tray-menu`, chosen in Settings; user
/// 2026-11-23: "sadržaj traya nije hardkodiran"), in their order; a card put in has its own line.
fn menu(shown: &Shown) -> Vec<MenuItem> {
    use qnc_tray_menu::Item;
    let line = |id, text, enabled| vec![MenuItem { id, text, enabled, check: None }];
    let item = |item: &Item| match item {
        Item::Status => line(STATUS, status(shown.running, shown.active), false),
        // Every process the tray started, with the windows and the background work.
        Item::StopAll => line(STOP_ALL, text("tray.stop_all"), shown.active > 0),
        Item::Eject => shown.cards.iter().zip(EJECT_FIRST..).flat_map(|((_, card), id)| line(id, fill("tray.eject", &[("card", card)]), true)).collect(),
        Item::Open => line(OPEN, text("tray.open"), true),
        Item::Projects => line(PROJECTS, text("tray.projects"), true),
        Item::Admin => line(ADMIN, text("tray.admin"), true),
        Item::Quit => line(QUIT, text("tray.quit"), true),
    };
    shown.items.iter().flat_map(item).collect()
}

/// The items the computer's setting shows (read again at every look); not read: every item.
fn menu_items(root: &Path) -> Vec<qnc_tray_menu::Item> {
    let hidden = qnc_tray_menu::hidden(root).unwrap_or_else(|error| {
        log(format!("menu setting not read: {error}"));
        Default::default()
    });
    qnc_tray_menu::shown(&hidden)
}

/// What runs, in one line: the ingest windows, else the work left in the background (a window
/// closed, its worker on), else waiting for a card.
fn status(running: usize, active: usize) -> String {
    if running > 0 {
        fill("tray.ingesting", &[("count", &running.to_string())])
    } else if active > 0 {
        fill("tray.background", &[("count", &active.to_string())])
    } else {
        text("tray.waiting")
    }
}

/// A card put in, as long as it is in.
struct CardIn {
    volume: qnc_source_volumes::Volume,
    /// Its name with its camera, as the user is told of it.
    name: String,
}

/// The cards, and those whose ingest waits: the guest is at the desktop, or the base a card is in
/// is being deleted.
#[derive(Default)]
struct Cards {
    here: Vec<CardIn>,
    waiting: Vec<qnc_source_volumes::Volume>,
    tries: std::collections::BTreeMap<String, u32>,
    /// The imports that say when their card could not be taken out.
    stay: Vec<(String, qnc_tray::Signal)>,
}

impl Cards {
    /// The import of the card of volume serial `serial` tells when it could not take the card out.
    fn listen(&mut self, serial: &str) {
        self.stay.retain(|(known, _)| known != serial);
        match qnc_tray::Signal::listen(&qnc_card_eject::stays_signal(serial)) {
            Ok(signal) => self.stay.push((serial.to_string(), signal)),
            Err(error) => log(format!("card {serial}: {error}")),
        }
    }

    fn name(&self, serial: &str) -> String {
        self.here.iter().find(|card| card.volume.serial_number == serial).map_or_else(|| serial.to_string(), |card| card.name.clone())
    }

    fn gone(&mut self, serial: &str) {
        self.here.retain(|card| card.volume.serial_number != serial);
        self.waiting.retain(|volume| volume.serial_number != serial);
        self.tries.retain(|key, _| key != serial);
    }

    /// The ones that waited are looked at again.
    fn release(&mut self, watch: &mut CardWatch) {
        for volume in self.waiting.drain(..) {
            watch.forget(&volume);
        }
    }
}

/// The bases being deleted, and those that could not be.
#[derive(Default)]
struct Deletes {
    running: Vec<(qnc_base_admin::Delete, qnc_ingest_base::IngestBase)>,
    refused: std::collections::BTreeMap<String, String>,
}

impl Deletes {
    fn start(&mut self, tray: &Tray, root: &Path, base: qnc_ingest_base::IngestBase) {
        if !self.running.iter().any(|(_, running)| running.id == base.id) {
            tray.notify(&text("tray.title"), &fill("tray.base_deleting", &[("base", &base.shown())]));
            self.running.push((qnc_base_admin::Delete::start(root, &base), base));
        }
    }

    /// Tells of the deletes that ended; whether any did.
    fn poll(&mut self, tray: &Tray) -> bool {
        let before = self.running.len();
        let refused = &mut self.refused;
        self.running.retain(|(delete, base)| {
            let Some(result) = delete.poll() else { return true };
            log(format!("base {} deleted: {result:?}", base.id));
            match result {
                Ok(()) => tray.notify(&text("tray.title"), &fill("tray.base_deleted", &[("base", &base.shown())])),
                Err(error) => {
                    refused.insert(base.id.clone(), error.clone());
                    fail(tray, fill("tray.base_delete_failed", &[("base", &base.shown()), ("error", &error)]));
                }
            }
            false
        });
        self.running.len() < before
    }
}

/// The computer's settings the tray works by, read again now and then: a change in Settings counts
/// without a new start.
struct Settings {
    items: Vec<qnc_tray_menu::Item>,
    language: String,
    /// The cards in the readers on the network are taken too: not in a Local mode, as the sources
    /// of an ingest are (`qnc-source-bindings`).
    network: bool,
}

impl Settings {
    fn read(root: &Path) -> Self {
        let local = matches!(qnc_tray_mode::read(root), Ok(Some(qnc_tray_mode::Mode::Local { .. })));
        let network = !local && qnc_card_readers::readers_of(root).is_ok_and(|readers| !readers.is_empty());
        Self { items: menu_items(root), language: qnc_ui_text::chosen_language(root), network }
    }
}

fn main() {
    qnc_dev_diagnostics::log_panics("qnc-ai-tray");
    let _one = match OneCopy::take("QNC-AI-tray") {
        Ok(Some(one)) => one,
        Ok(None) => {
            log("not started: another copy runs".into());
            return;
        }
        Err(error) => {
            log(format!("not started: {error}"));
            return;
        }
    };
    let root = qnc_dev_diagnostics::resolve_qnc_root().unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    // Everything the tray starts and all that starts in turn ends with the tray: quitting, or a
    // crash (user 2026-11-17: the user has no sign of work left in the background).
    let job = match qnc_process_job::Job::new() {
        Ok(job) => job,
        Err(error) => {
            log(format!("not started: {error}"));
            return;
        }
    };
    let mut settings = Settings::read(&root);
    let mut settings_read = Instant::now();
    let mut shown = Shown { items: settings.items.clone(), language: settings.language.clone(), ..Default::default() };
    let tray = match Tray::start(&format!("{}: {}", text("tray.title"), text("tray.waiting")), menu(&shown), Some(qnc_app_mark::qnc_mark)) {
        Ok(tray) => tray,
        Err(error) => {
            log(format!("not started: {error}"));
            return;
        }
    };
    log("started".into());
    // The system itself says when a disk was put in or taken out (user 2026-12-27).
    let disks = match qnc_disk_events::DiskEvents::listen() {
        Ok(disks) => disks,
        Err(error) => {
            log(format!("not started: {error}"));
            fail(&tray, error);
            return;
        }
    };
    // A card of a camera the tray knows: the system does not open File Explorer for it, the
    // tray's ingest opens (user 2026-11-14). Any other disk: AutoPlay as the user set it.
    let _autoplay = {
        let root = root.clone();
        qnc_autoplay_guard::guard(Box::new(move |disk, serial| {
            let volume = qnc_source_volumes::Volume { root: disk.to_path_buf(), serial_number: format!("{serial:08x}"), volume_name: None };
            let card = qnc_card_watch::catalog(&root).is_ok_and(|catalog| matches!(qnc_card_watch::what_is(&catalog, volume), Found::Card { .. }));
            log(format!("autoplay disk={} card={card}", disk.display()));
            card
        }))
        .map_err(|error| log(format!("autoplay not taken: {error}")))
        .ok()
    };
    // The camera profiles, to name a card's camera by its model.
    let (profiles, _) = qnc_camera_profiles::read_profiles(&root.join(qnc_camera_profiles::PROFILE_DIR));
    log(format!("root {}", root.display()));
    let mut ingest = Windows { open: Vec::new(), job, admin: None, bases: Vec::new() };
    // The question before all the work is stopped: true when the user quits.
    let mut stop_asked: Option<(std::sync::mpsc::Receiver<Option<String>>, bool)> = None;
    let mut quit_asked: Option<std::sync::mpsc::Receiver<bool>> = None;
    // The bases to delete once their work has stopped (and whether the tray quits after).
    let mut to_delete: Option<(Vec<qnc_ingest_base::IngestBase>, bool, Instant)> = None;
    let mut deletes = Deletes::default();
    let mut quit_when_deleted = false;
    let mut ejecting: Vec<(String, std::sync::mpsc::Receiver<Result<(), qnc_card_eject::EjectError>>)> = Vec::new();
    let mut catalog = None;
    let mut catalog_read: Option<Instant> = None;
    let mut watch = CardWatch::new();
    let mut cards = Cards::default();
    // The disks are looked at now, and until then a few times more.
    let mut look_until = Some(Instant::now());
    let mut looked: Option<Instant> = None;
    let mut first = true;
    // Incoming with automatic ingest: what arrived, once it stopped changing, is ingested (user 2026-11-24).
    let mut incoming = qnc_incoming_watch::IncomingWatch::new();
    loop {
        if settings_read.elapsed() >= LOOK {
            settings_read = Instant::now();
            let now = Settings::read(&root);
            if now.language != settings.language {
                if let Err(error) = qnc_ui_text::speak(&root, &now.language) {
                    log(format!("language {} not taken: {error}", now.language));
                }
            }
            settings = now;
            // A card that waited for a user to sign in.
            if !cards.waiting.is_empty() && deletes.running.is_empty() && !guest_here(&root) {
                cards.release(&mut watch);
                look_until = Some(Instant::now());
            }
            // Only the readers on the network are looked at in turns: the system does not tell of them.
            if settings.network {
                look_until = look_until.or(Some(Instant::now()));
            }
        }
        let now = Shown {
            running: ingest.running(),
            active: ingest.work(),
            cards: cards.here.iter().filter(|card| !on_network(&card.volume)).map(|card| (card.volume.serial_number.clone(), card.name.clone())).collect(),
            items: settings.items.clone(),
            language: settings.language.clone(),
        };
        if shown != now {
            tray.set_menu(menu(&now));
            tray.set_tip(&format!("{}: {}", text("tray.title"), status(now.running, now.active)));
            if (shown.active > 0) != (now.active > 0) {
                log(format!("work running={} processes={}", now.running, now.active));
            }
            shown = now;
        }
        // Stopping is asked what becomes of the partial ingest: kept (it goes on when the card is
        // put in again) or deleted (user 2026-11-17: "ako zaustavljam proces onda ne treba nuditi
        // spremanje napravljenog, brisanje ili spremanje").
        if let Some(answer) = stop_asked.as_ref().and_then(|(answer, _)| answer.try_recv().ok()) {
            let (_, quit) = stop_asked.take().expect("asked");
            log(format!("stop asked quit={quit}: {answer:?}"));
            match answer.as_deref() {
                Some(KEEP) if quit => {
                    log("quit: the work stops, the partial ingest kept".into());
                    return;
                }
                Some(KEEP) => {
                    match ingest.job.stop() {
                        Ok(()) => tray.notify(&text("tray.title"), &text("tray.stopped")),
                        Err(error) => fail(&tray, error),
                    }
                    ingest.bases.clear();
                }
                Some(DELETE) => {
                    // Only the bases whose ingest is not done are the partial ingest (audit
                    // 2026-11-29 C-K1, user): a base whose clips are all imported and heard stays,
                    // and so does one whose progress cannot be read (what is not known to be partial
                    // is not deleted).
                    let partial: Vec<_> = std::mem::take(&mut ingest.bases)
                        .into_iter()
                        .filter(|base| match qnc_work_progress::progress_of(&root, &base.id) {
                            Ok(progress) => !(progress.complete() || progress.ready_for_qnc()),
                            Err(error) => {
                                log(format!("base {} kept, its progress was not read: {error}", base.id));
                                false
                            }
                        })
                        .collect();
                    if let Err(error) = ingest.job.stop() {
                        fail(&tray, error);
                    }
                    // Deleted once nothing of the job holds the base's files any more.
                    to_delete = Some((partial, quit, Instant::now()));
                }
                _ => {}
            }
        }
        if let Some((bases, quit, since)) = to_delete.take_if(|(_, _, since)| ingest.job.active() == 0 || since.elapsed() >= Duration::from_secs(10)) {
            log(format!("deleting {} bases quit={quit} after {} ms", bases.len(), since.elapsed().as_millis()));
            for base in bases {
                deletes.start(&tray, &root, base);
            }
            quit_when_deleted = quit;
        }
        // A card of a base that is gone, or stays after all, goes on.
        if deletes.poll(&tray) {
            cards.release(&mut watch);
            look_until = Some(Instant::now());
        }
        if quit_when_deleted && to_delete.is_none() && deletes.running.is_empty() {
            log("quit: the partial ingest deleted".into());
            return;
        }
        if let Some(sure) = quit_asked.as_ref().and_then(|answer| answer.try_recv().ok()) {
            quit_asked = None;
            if sure {
                log("quit".into());
                return;
            }
        }
        ejecting.retain(|(card, answer)| {
            let Ok(result) = answer.try_recv() else { return true };
            log(format!("card {card} taken out: {result:?}"));
            match result {
                Ok(()) => tray.notify(&text("tray.title"), &fill("tray.ejected", &[("card", card)])),
                Err(qnc_card_eject::EjectError::InUse) => tray.alert("eject", &text("tray.title"), &fill("tray.eject_in_use", &[("card", card)]), &text("tray.ok")),
                Err(error) => tray.alert("eject", &text("tray.title"), &fill("tray.eject_failed", &[("card", card), ("error", &error.to_string())]), &text("tray.ok")),
            }
            false
        });
        for (serial, _) in cards.stay.iter().filter(|(_, signal)| signal.fired()) {
            tray.alert("eject", &text("tray.title"), &fill("tray.card_stays", &[("card", &cards.name(serial))]), &text("tray.ok"));
        }
        while let Some(event) = tray.try_event() {
            match event {
                // The guest at the desktop only reads (user 2026-12-26): nothing is started, stopped or deleted for them.
                TrayEvent::Menu(id) if (matches!(id, STOP_ALL | ADMIN) || (id == QUIT && ingest.work() > 0)) && guest_here(&root) => {
                    log(format!("menu {id} refused: the guest is at the desktop"));
                    tray.notify(&text("tray.title"), &text("tray.guest"));
                }
                // Work running is asked about first: quitting stops it.
                TrayEvent::Menu(QUIT) if ingest.work() > 0 => {
                    if stop_asked.is_none() {
                        stop_asked = Some((ask_stop(&tray, "tray.quit_ask"), true));
                    }
                }
                // A base being deleted is deleted first (audit 2026-11-29 C-V5): a quit in the
                // middle of it left the base half deleted and closing for good.
                TrayEvent::Menu(QUIT) if to_delete.is_some() || !deletes.running.is_empty() => {
                    log("quit: once the base is deleted".into());
                    quit_when_deleted = true;
                    tray.notify(&text("tray.title"), &text("tray.quit_after_delete"));
                }
                // The tray is always there: every quit is asked about (rule of 2026-11-29).
                TrayEvent::Menu(QUIT) => {
                    if quit_asked.is_none() {
                        quit_asked = Some(tray.confirm(&text("tray.title"), &text("tray.quit_sure")));
                    }
                }
                TrayEvent::Menu(STOP_ALL) if stop_asked.is_none() && ingest.work() > 0 => {
                    stop_asked = Some((ask_stop(&tray, "tray.stop_ask"), false));
                }
                TrayEvent::Menu(ADMIN) => open_admin(&tray, &root, &mut ingest),
                TrayEvent::Menu(PROJECTS) => open_projects(&tray, &root),
                TrayEvent::Menu(OPEN) => match qnc_ai_open::desktop(&root) {
                    Ok(()) => log("desktop opened".into()),
                    Err(error) => {
                        log(format!("desktop failed: {error}"));
                        tray.alert("desktop", &text("tray.title"), &fill("tray.open_failed", &[("error", &error)]), &text("tray.ok"));
                    }
                },
                TrayEvent::Menu(id) if id >= EJECT_FIRST => {
                    let chosen = shown.cards.get((id - EJECT_FIRST) as usize);
                    let card = chosen.and_then(|(serial, _)| cards.here.iter().find(|card| card.volume.serial_number == *serial));
                    if let Some(card) = card.filter(|card| !ejecting.iter().any(|(name, _)| *name == card.name)) {
                        let (send, answer) = std::sync::mpsc::channel();
                        let disk = card.volume.root.clone();
                        std::thread::spawn(move || _ = send.send(qnc_card_eject::eject(&disk)));
                        ejecting.push((card.name.clone(), answer));
                    }
                }
                TrayEvent::Menu(_) => {}
            }
        }
        if catalog.is_none() && catalog_read.is_none_or(|at| at.elapsed() >= CATALOG_AGAIN) {
            catalog_read = Some(Instant::now());
            match qnc_card_watch::catalog(&root) {
                Ok(read) => catalog = Some(read),
                Err(error) => {
                    log(format!("no camera catalog: {error}"));
                    tray.notify(&text("tray.title"), &fill("tray.no_catalog", &[("error", &error)]));
                }
            }
        }
        if disks.changed() {
            log("the system said: the disks changed".into());
            look_until = Some(Instant::now() + FOR);
            looked = None;
        }
        if let (Some(catalog), Some(until), true) = (&catalog, look_until, looked.is_none_or(|at| at.elapsed() >= AGAIN)) {
            looked = Some(Instant::now());
            if Instant::now() >= until {
                look_until = None;
            }
            watch.with_readers(settings.network.then_some(root.as_path()));
            for found in watch.look(catalog) {
                match found {
                    Found::Card { volume, cameras, .. } => {
                        // The card's own records are read before anything starts: a card that does not
                        // give them yet is looked at again, never ingested half (user 2026-12-27: no
                        // waiting at a guess).
                        match qnc_card_watch::card_originals(catalog, &volume) {
                            Ok(originals) => {
                                cards.tries.remove(&volume.serial_number);
                                // The model the camera profiles recognise ("Sony ILME-FX3A"), else the
                                // camera families of the catalog (user 2026-11-13).
                                let camera = qnc_card_watch::camera_of(catalog, &profiles, &volume).unwrap_or_else(|| cameras.join(", "));
                                card_in(&tray, &root, &mut ingest, &mut cards, &mut deletes, volume, &camera, &originals);
                            }
                            Err(error) => unreadable(&tray, &mut watch, &mut cards, &mut look_until, volume, error),
                        }
                    }
                    Found::Unknown { volume } => {
                        let disk = volume.root.display().to_string();
                        log(format!("unknown disk={disk} serial={}", volume.serial_number));
                        // The disks in when the tray starts only log.
                        if !first {
                            tray.notify(&text("tray.title"), &fill("tray.unknown", &[("disk", &disk)]));
                        }
                    }
                    Found::Unreadable { volume, error } => unreadable(&tray, &mut watch, &mut cards, &mut look_until, volume, error),
                    Found::Gone { volume } => {
                        log(format!("gone disk={} serial={}", volume.root.display(), volume.serial_number));
                        cards.gone(&volume.serial_number);
                    }
                }
            }
            first = false;
        }
        match incoming.look(&root) {
            Some(Ok(uri)) => {
                if !open_incoming(&tray, &root, &mut ingest, &uri) {
                    incoming.again();
                }
            }
            Some(Err(error)) => log(format!("incoming: {error}")),
            None => {}
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

/// Whether the card is in a reader on the network, which this computer cannot take it out of.
fn on_network(volume: &qnc_source_volumes::Volume) -> bool {
    volume.root.to_string_lossy().starts_with("\\\\")
}

/// A disk that cannot be read yet is looked at again, a few times; then the user is told.
fn unreadable(tray: &Tray, watch: &mut CardWatch, cards: &mut Cards, look_until: &mut Option<Instant>, volume: qnc_source_volumes::Volume, error: String) {
    let disk = volume.root.display().to_string();
    let count = cards.tries.entry(volume.serial_number.clone()).or_default();
    *count += 1;
    log(format!("unreadable disk={disk} try={count} error={error}"));
    if *count < READ_TRIES {
        watch.forget(&volume);
        *look_until = (*look_until).max(Some(Instant::now() + AGAIN));
    } else {
        tray.notify(&text("tray.title"), &fill("tray.unreadable", &[("disk", &disk), ("error", &error)]));
    }
}

/// A card that can be read: its ingest starts, goes on in its base, or the user is told why not.
#[allow(clippy::too_many_arguments)]
fn card_in(tray: &Tray, root: &Path, ingest: &mut Windows, cards: &mut Cards, deletes: &mut Deletes, volume: qnc_source_volumes::Volume, camera: &str, originals: &[String]) {
    let serial = volume.serial_number.clone();
    let card = volume.volume_name.clone().unwrap_or_else(|| volume.root.display().to_string());
    log(format!("card disk={} serial={serial} camera={camera} clips={}", volume.root.display(), originals.len()));
    cards.here.retain(|here| here.volume.serial_number != serial);
    cards.here.push(CardIn { volume: volume.clone(), name: format!("{card} ({camera})") });
    // A card waits while the guest is at the desktop, until a user signs in.
    if guest_here(root) {
        log(format!("card serial={serial} waits: the guest is at the desktop"));
        tray.notify(&text("tray.title"), &text("tray.guest"));
        return cards.waiting.push(volume);
    }
    if ingest.runs_card(&serial) {
        return; // its window takes the card back
    }
    let title = text("tray.title");
    let said = |code: &str, base: &str, count: usize| fill(code, &[("card", &card), ("camera", camera), ("base", base), ("count", &count.to_string())]);
    // A card an earlier base already has whole is only told, no base is made (user 2026-11-17:
    // "tray neka samo javi da je kartica već uvezena"); not compared, it is ingested as new.
    match qnc_ingest_base::known_card(root, &volume.source_uri(), originals) {
        // Its base is being deleted, or a delete was left half done: it is finished, then the card
        // is ingested as new (user 2026-12-27: the card waited for good and nobody was told).
        Ok(Some(known)) if qnc_ingest_base::closing(root, &known.base.id) => {
            log(format!("card serial={serial} waits: its base {} is being deleted", known.base.label()));
            if let Some(error) = deletes.refused.get(&known.base.id) {
                return fail(tray, fill("tray.base_delete_failed", &[("base", &known.base.shown()), ("error", error)]));
            }
            deletes.start(tray, root, known.base);
            return cards.waiting.push(volume);
        }
        // Its ingest was stopped before the end: it goes on in that base.
        Ok(Some(known)) if known.new.is_empty() && known.unfinished > 0 => {
            log(format!("card serial={serial} known base={} unfinished={}: goes on in that base", known.base.label(), known.unfinished));
            // Only an older day the user left out is not imported: the run asks about it again.
            let older = qnc_ingest_base::held(root, &known.base.id).is_ok_and(|held| held.clips.len() >= known.unfinished);
            tray.notify(&title, &said(if older { "tray.card_older" } else { "tray.card_goes_on" }, &known.base.shown(), known.unfinished));
            cards.listen(&serial);
            return open_window(tray, root, ingest, known.base, Some(&serial), true, None);
        }
        Ok(Some(known)) if known.new.is_empty() => {
            log(format!("card serial={serial} known base={} had={}: nothing new, no base made", known.base.label(), known.had));
            return tray.notify(&title, &said("tray.card_known", &known.base.shown(), known.had));
        }
        Ok(_) => {}
        Err(error) => log(format!("card serial={serial} not compared with the bases: {error}")),
    }
    let Some(orchestrator) = orchestrator(tray, root) else { return };
    match orchestrator.card_base(root, camera) {
        Ok(base) => {
            tray.notify(&title, &said("tray.card_ingest", base.label(), 0));
            cards.listen(&serial);
            open_window(tray, root, ingest, base, Some(&serial), false, None);
        }
        Err(error) => fail(tray, error),
    }
}

/// Whether the guest sits at the desktop of `root`: it keeps a name while they do.
fn guest_here(root: &Path) -> bool {
    matches!(OneCopy::take(&qnc_ai_open::guest_name(root)), Ok(None))
}

/// Incoming ingested as a folder into its own base (one base for Incoming, named by it, its clips
/// kept and the new ones added on every ingest), with a window as a folder's; false when it could not
/// start now (its window still works: the next look takes it again).
fn open_incoming(tray: &Tray, root: &Path, ingest: &mut Windows, uri: &str) -> bool {
    let name = text("tray.incoming_base");
    let known = qnc_ingest_base::all(root).ok().and_then(|bases| bases.into_iter().find(|base| base.name.starts_with(&format!("{} {name} ", qnc_ingest_base::NAME_PREFIX))));
    if known.as_ref().is_some_and(|base| ingest.runs_base(&base.id)) {
        return false;
    }
    // Without an orchestrator, or a base that cannot be made, it is said once and not tried again
    // until Incoming changes.
    let Some(orchestrator) = orchestrator(tray, root) else { return true };
    match orchestrator.folder_base(root, &name, known.as_ref().map(|base| base.id.as_str())) {
        Ok(base) => {
            log(format!("incoming {uri} into base {}", base.id));
            open_window(tray, root, ingest, base, None, false, Some(uri));
            true
        }
        Err(error) => {
            fail(tray, error);
            true
        }
    }
}

/// The orchestrator chosen for the tray on this computer; not chosen is told, nothing is ingested.
fn orchestrator(tray: &Tray, root: &Path) -> Option<qnc_ingest_orchestrator::Orchestrator> {
    match qnc_ingest_orchestrator::chosen(root, qnc_ingest_orchestrator::TRAY) {
        Ok(orchestrator) => Some(orchestrator),
        Err(error) => {
            log(format!("no orchestrator: {error}"));
            tray.alert("orchestrator", &text("tray.title"), &fill("tray.no_orchestrator", &[("error", &error)]), &text("tray.ok"));
            None
        }
    }
}

fn fail(tray: &Tray, error: String) {
    log(format!("ingest failed: {error}"));
    tray.alert("ingest", &text("tray.title"), &fill("tray.ingest_failed", &[("error", &error)]), &text("tray.ok"));
}

/// The ingest windows this tray started: one per base, each with the card it ingests (user
/// 2026-11-14: each base its own window and background worker, at the same time); `job` holds
/// them and every process they start, which end with the tray.
struct Windows {
    open: Vec<(String, Option<String>, std::process::Child)>,
    job: qnc_process_job::Job,
    /// The bases the work since the last stop went into: a stop that deletes deletes these.
    bases: Vec<qnc_ingest_base::IngestBase>,
    /// The administrator's form, held too but no work.
    admin: Option<std::process::Child>,
}

impl Windows {
    /// How many processes work: the ingest windows, their background workers and theirs (the
    /// administrator's form is no work).
    fn work(&mut self) -> usize {
        let admin = self.admin.as_mut().is_some_and(|child| matches!(child.try_wait(), Ok(None)));
        self.job.active().saturating_sub(usize::from(admin))
    }

    /// The windows that ended are let go.
    fn prune(&mut self) {
        self.open.retain_mut(|(_, _, child)| matches!(child.try_wait(), Ok(None)));
    }

    fn running(&mut self) -> usize {
        self.prune();
        self.open.len()
    }

    /// Whether a window ingests the card of volume serial `serial`.
    fn runs_card(&mut self, serial: &str) -> bool {
        self.prune();
        self.open.iter().any(|(_, card, _)| card.as_deref().is_some_and(|card| card.eq_ignore_ascii_case(serial)))
    }

    /// Whether a window works in the base `id`.
    fn runs_base(&mut self, id: &str) -> bool {
        self.prune();
        self.open.iter().any(|(base, _, _)| base == id)
    }
}

/// The ingest window of a base (beside this program), pinned to the base the orchestrator gave
/// (`QNC_WORK_PROJECT`). `card`: the one card it
/// ingests. Its helper programs share one hidden console.
fn open_window(tray: &Tray, root: &Path, ingest: &mut Windows, base: qnc_ingest_base::IngestBase, card: Option<&str>, goes_on: bool, folder_uri: Option<&str>) {
    log(format!("ingest base {} {} card={card:?}", base.name, base.uri));
    if ingest.runs_base(&base.id) {
        return;
    }
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|folder| folder.join(format!("qnc-ai-card-ingest{}", std::env::consts::EXE_SUFFIX))))
        .unwrap_or_default();
    // The work is the run's, a program without a window (user 2026-12-01: no form does any work).
    if card.is_some() || folder_uri.is_some() {
        let mut args: Vec<&str> = Vec::new();
        if let Some(card) = card {
            args.extend(["--card", card]);
        }
        if let Some(uri) = folder_uri {
            args.extend(["--folder-uri", uri]);
        }
        if goes_on {
            args.push("--goes-on");
        }
        match qnc_ai_open::run_card_ingest(root, &base.id, &args) {
            Ok(child) => {
                log(format!("ingest run started base={} {args:?}", base.id));
                if let Err(error) = ingest.job.take(&child) {
                    log(format!("ingest run not held by the tray: {error}"));
                }
            }
            Err(error) => return fail(tray, error),
        }
    }
    let mut command = std::process::Command::new(&program);
    command.current_dir(root).env("QNC_ROOT", root).env(qnc_work_settings::PINNED_PROJECT_ENV, &base.id);
    // A folder given (Incoming): Selected without being picked.
    if let Some(uri) = folder_uri {
        command.arg("--folder-uri").arg(uri);
    }
    if goes_on {
        command.arg("--goes-on");
    }
    if let Some(card) = card {
        command.arg("--card").arg(card);
    }
    // Where it opens: after the windows open now, not behind them (user 2026-11-14).
    command.arg("--place").arg(ingest.running().to_string());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    match command.spawn() {
        Ok(child) => {
            log(format!("ingest opened {} base={}", program.display(), base.id));
            if let Err(error) = ingest.job.take(&child) {
                log(format!("ingest window not held by the tray: {error}"));
            }
            ingest.open.push((base.id.clone(), card.map(str::to_string), child));
            if !ingest.bases.iter().any(|known| known.id == base.id) {
                ingest.bases.push(base.clone());
            }
        }
        Err(error) => fail(tray, error.to_string()),
    }
}

/// The administrator's form, beside this program (it keeps one copy itself).
fn open_admin(tray: &Tray, root: &Path, ingest: &mut Windows) {
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|folder| folder.join(format!("qnc-ai-admin{}", std::env::consts::EXE_SUFFIX))))
        .unwrap_or_default();
    match std::process::Command::new(&program).current_dir(root).env("QNC_ROOT", root).spawn() {
        Ok(child) => {
            log("administration opened".into());
            if let Err(error) = ingest.job.take(&child) {
                log(format!("administration not held by the tray: {error}"));
            }
            ingest.admin = Some(child);
        }
        Err(error) => {
            log(format!("administration failed {}: {error}", program.display()));
            tray.alert("admin", &text("tray.title"), &fill("tray.admin_failed", &[("error", &error.to_string())]), &text("tray.ok"));
        }
    }
}

/// The answers of the question before the work stops.
const KEEP: &str = "keep";
const DELETE: &str = "delete";

/// The question before the work stops: keep the partial ingest, delete it, or not stop (Enter).
fn ask_stop(tray: &Tray, question: &str) -> std::sync::mpsc::Receiver<Option<String>> {
    let buttons = [(KEEP, text("card_ingest.partial_keep")), (DELETE, text("card_ingest.partial_delete")), ("cancel", text("ask.cancel"))];
    tray.choose(&text("tray.title"), &text(question), &buttons, "cancel")
}

/// The Projects form (user 2026-11-27): the user's stories to open or delete; one copy runs.
fn open_projects(tray: &Tray, root: &Path) {
    match qnc_ai_open::open(root, "qnc-ai-projects") {
        Ok(program) => log(format!("projects opened {}", program.display())),
        Err(error) => {
            log(format!("projects failed: {error}"));
            tray.alert("projects", &text("tray.title"), &fill("tray.projects_failed", &[("error", &error)]), &text("tray.ok"));
        }
    }
}
