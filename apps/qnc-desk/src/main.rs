//! The QNC desktop (user 2026-12-26: "zajednicki desktop, ne aplikacija"; navigation on top, at the
//! bottom or down a side, set in Settings): the window, its navigation and an empty middle.
//!
//! It listens to system codes only (user 2026-12-26: "navigacija se zasniva na siframa, ista radnja
//! se moze pozvati tipkom, misem ili trackpadom, touch screenom"): a key gives a code through the
//! catalog (scope `desktop`, the preset of the user), a click or a touch gives the code of what it is
//! on, and [`App::act`] does it, never asking what device called.

#![windows_subsystem = "windows"]

use std::{path::PathBuf, sync::Mutex, time::{Duration, Instant}};

use eframe::egui;
use qnc_ai_open::How;
use qnc_desk_forms::DeskForms;
use qnc_tray::{OneCopy, Signal};
use qnc_action_event::ActionEvent;
use qnc_desk_navigation::Item;
use qnc_desk_place::Place;
use qnc_user_gate::{Answer, Gate};
use qnc_desktop_theme::Theme;
use qnc_keyboard_shortcut::ShortcutCatalog;

const CATALOG: &str = include_str!("../../../contracts/qnc-keyboard-shortcuts.json");
/// The keys of the desktop in the catalog.
const SCOPE: &str = "desktop";
const READ_EVERY: Duration = Duration::from_secs(1);
/// How often the other programs' signals are looked at.
const LISTEN_EVERY: Duration = Duration::from_millis(200);

/// Who the desktop begins again with, and the forms it then shows: a user begins with a program of
/// their own.
static AGAIN: Mutex<Option<Again>> = Mutex::new(None);

struct Again {
    who: &'static str,
    forms: Vec<String>,
}

/// Says to the desktop begun again who it is for; without it it opens for looking.
const WHO: &str = "QNC_DESK_WHO";
const USER: &str = "user";
const GUEST: &str = "guest";

struct App {
    root: PathBuf,
    bar: qnc_title_bar::TitleBar,
    catalog: ShortcutCatalog,
    items: Vec<Item>,
    /// The action of the item chosen last.
    chosen: Option<String>,
    place: Place,
    read: Instant,
    /// The forms in the middle, and the signals of the other programs that ask for one.
    forms: DeskForms,
    signals: Vec<(&'static str, Signal)>,
    front: qnc_window_front::WindowFront,
    /// Asks who works here when something is to be written; `None` while it does not.
    gate: Option<Gate>,
    /// Whether it asked someone who only looked.
    looking: bool,
    /// Kept while the guest sits here: the tray starts nothing for them.
    guest: Option<OneCopy>,
    /// The form that waits for the sign-in (Settings).
    waiting: Option<String>,
    /// The style the look was made with.
    styled: u64,
}

fn main() -> eframe::Result<()> {
    qnc_dev_diagnostics::log_panics("qnc-desk");
    let root = qnc_dev_diagnostics::resolve_qnc_root().unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    // One desktop runs for a root: a second one hands over what it was started for, or only brings it up.
    let args: Vec<String> = std::env::args().collect();
    let forms: Vec<String> = args.windows(2).filter(|pair| pair[0] == qnc_ai_open::SHOW).map(|pair| pair[1].clone()).collect();
    let shown = forms.first().cloned();
    let who = std::env::var(WHO).ok();
    std::env::remove_var(WHO);
    // Started by its shortcut it opens on Ingest (user 2026-12-27).
    let forms = if forms.is_empty() { vec![qnc_ai_open::INGEST.to_string()] } else { forms };
    let one = match OneCopy::take(&qnc_ai_open::one_name(&root)) {
        Ok(None) => {
            Signal::fire(&qnc_ai_open::signal(&root, shown.as_deref().unwrap_or(qnc_ai_open::FRONT)));
            return Ok(());
        }
        one => one,
    };
    // Looking is free: who works here is asked when something is to be written (user 2026-12-27).
    match who.as_deref() {
        Some(USER) => {}
        Some(GUEST) => qnc_user_settings::enter_as_guest(),
        _ => qnc_user_settings::browse(),
    }
    let signals = listen(&root);
    let catalog = ShortcutCatalog::from_json_str(CATALOG).unwrap_or_else(|error| panic!("qnc-desk: {error}"));
    let items = qnc_desk_navigation::items().unwrap_or_else(|error| panic!("qnc-desk: {error}"));
    let theme = Theme::from_contract(qnc_desktop_theme::shell());
    let begun = root.clone();
    let ran = qnc_form_window::run_with_own_bar("QNC Desktop", move |cc| {
        qnc_desktop_theme::apply(&cc.egui_ctx, &theme);
        let mut app = App::new(root, catalog, items);
        app.read_place();
        app.signals = signals;
        let ctx = cc.egui_ctx.clone();
        qnc_ai_open::hold(move || ctx.request_repaint());
        if qnc_guest::here() && !qnc_user_settings::browsing() {
            app.guest = keep_guest_name(&app.root);
        }
        for form in &forms {
            app.show_form(form, How::Plain);
        }
        app
    });
    // Another user begins with a program of their own: nothing of the one before stays in it.
    if let Some(again) = AGAIN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take() {
        drop(one);
        let shows = again.forms.iter().flat_map(|form| [qnc_ai_open::SHOW, form.as_str()]);
        let started = std::env::current_exe().and_then(|program| std::process::Command::new(program).env("QNC_ROOT", &begun).env(WHO, again.who).args(shows).spawn());
        if let Err(error) = started {
            qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("desktop not started for another user: {error}"));
        }
    }
    ran
}

/// The signals the other programs of this root give the desktop, one for each form.
fn listen(root: &std::path::Path) -> Vec<(&'static str, Signal)> {
    let mut signals = Vec::new();
    for name in qnc_ai_open::FORMS.into_iter().chain([qnc_ai_open::FRONT]) {
        match Signal::listen(&qnc_ai_open::signal(root, name)) {
            Ok(signal) => signals.push((name, signal)),
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("desktop does not listen for {name}: {error}")),
        }
    }
    signals
}

/// The name that tells the tray the guest is here. The tray takes it for a moment when it looks, so it is tried again.
fn keep_guest_name(root: &std::path::Path) -> Option<OneCopy> {
    let name = qnc_ai_open::guest_name(root);
    for _ in 0..50 {
        match OneCopy::take(&name) {
            Ok(Some(kept)) => return Some(kept),
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(error) => {
                qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("the tray is not told of the guest: {error}"));
                return None;
            }
        }
    }
    None
}

fn log(line: String) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line);
}

impl App {
    fn new(root: PathBuf, catalog: ShortcutCatalog, items: Vec<Item>) -> Self {
        qnc_form_look::about(&["title_bar", "navigation", "colors"]);
        Self { bar: qnc_title_bar::TitleBar::new("QNC", root.clone()).with_settings().with_work(), forms: DeskForms::new(root.clone()), signals: Vec::new(), gate: None, looking: false, guest: None, waiting: None, front: Default::default(), root, catalog, items, chosen: None, place: Place::Top, read: Instant::now(), styled: qnc_style::version() }
    }

    /// Asks who works here, over the forms; until it is answered only the window's own buttons work.
    fn ask_user(&mut self) {
        if self.gate.is_some() {
            return;
        }
        self.looking = qnc_user_settings::browsing();
        self.gate = Some(Gate::new(self.root.clone()));
        self.bar.set_only_window(true);
    }

    fn answered(&mut self, ctx: &egui::Context, answer: Answer) {
        self.gate = None;
        self.bar.set_only_window(false);
        let waiting = self.waiting.take();
        // What was wanted while it asked is over.
        qnc_guest::change_asked();
        match answer {
            Answer::Left => {}
            // Whoever looked goes on looking, and is asked no more.
            Answer::Guest if self.looking => self.guest = keep_guest_name(&self.root),
            Answer::Guest => self.begin_again(ctx, GUEST, self.forms.open()),
            Answer::SignedIn => {
                let mut forms = self.forms.open();
                if !self.keep_project() {
                    forms = vec![qnc_ai_open::PROJECTS.to_string()];
                }
                forms.extend(waiting);
                self.begin_again(ctx, USER, forms);
            }
        }
    }

    /// The project looked at becomes the one the user works in; false when it is another user's.
    fn keep_project(&self) -> bool {
        let Some(project) = qnc_work_settings::guest_project() else { return true };
        let kept = qnc_ingest_base::my_stories(&self.root).and_then(|mine| if mine.contains(&project) { qnc_ingest_base::open_story(&self.root, &project).map(|_| true) } else { Ok(false) });
        kept.unwrap_or_else(|error| {
            log(format!("desktop did not keep the project for the user: {error}"));
            false
        })
    }

    /// Nothing of the one before stays in the program: it ends and begins again with `forms`.
    fn begin_again(&self, ctx: &egui::Context, who: &'static str, forms: Vec<String>) {
        *AGAIN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Again { who, forms });
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Shows a form; Settings only change things, so they wait for the sign-in.
    fn show_form(&mut self, name: &str, how: How) {
        if name == qnc_ai_open::SETTINGS && qnc_user_settings::browsing() {
            self.waiting = Some(name.to_string());
            return self.ask_user();
        }
        self.forms.show(name, how);
    }

    /// A setting that cannot be read leaves the navigation where it stands and is told in the log.
    fn read_place(&mut self) {
        self.read = Instant::now();
        match qnc_desk_place::chosen(&self.root) {
            Ok(place) => self.place = place,
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("desk navigation: {error}")),
        }
    }

    /// Does one system action, whatever device it came from.
    fn act(&mut self, ctx: &egui::Context, event: &ActionEvent) {
        // The gear opens Settings over the form; pressed again it closes them.
        if event.action_id == qnc_title_bar::SETTINGS_OPEN && self.forms.floats(qnc_ai_open::SETTINGS) {
            self.forms.close(qnc_ai_open::SETTINGS);
            ctx.request_repaint();
            return;
        }
        if event.action_id == qnc_title_bar::SETTINGS_OPEN && self.gate.is_none() && qnc_user_settings::browsing() {
            return self.show_form(qnc_ai_open::SETTINGS, How::Plain);
        }
        if self.bar.act(ctx, event) || self.gate.is_some() {
            return;
        }
        if self.items.iter().any(|item| item.action_id == event.action_id) {
            self.chosen = Some(event.action_id.clone());
            ctx.request_repaint();
        }
    }

    /// The forms asked for here and by the other programs; one asked from outside brings the window up.
    fn take_asked(&mut self, ctx: &egui::Context) {
        let asked: Vec<&str> = self.signals.iter().filter(|(_, signal)| signal.fired()).map(|(name, _)| *name).collect();
        for name in asked {
            if name != qnc_ai_open::FRONT {
                self.show_form(name, How::Plain);
            }
            self.front.bring(ctx);
        }
        self.front.follow(ctx);
        for asked in self.forms.take_asked_but(qnc_ai_open::SETTINGS) {
            self.show_form(&asked, How::Plain);
        }
        if qnc_guest::change_asked() {
            self.ask_user();
        }
        let title = self.forms.title().map_or("QNC".to_string(), |form| format!("QNC   {form}"));
        self.bar.set_title(title);
    }

    fn show(&mut self, ctx: &egui::Context) {
        if self.styled != qnc_style::version() {
            self.styled = qnc_style::version();
            qnc_desktop_theme::apply(ctx, &Theme::from_contract(qnc_desktop_theme::shell()));
        }
        for action_id in qnc_key_intents::action_ids(ctx, &self.catalog, &[SCOPE], "") {
            self.act(ctx, &ActionEvent::key(action_id));
        }
        let mut asked = None;
        let gated = self.gate.is_some();
        let Self { bar, items, chosen, place, .. } = self;
        bar.show_with(ctx, |ui, rect| {
            if *place == Place::Top && !gated {
                asked = qnc_desk_navigation::in_title_bar(ui, rect, items, chosen.as_deref());
            }
        });
        if !gated {
            asked = asked.or(qnc_desk_navigation::beside(ctx, *place, items, chosen.as_deref()));
        }
        if let Some(event) = asked {
            self.act(ctx, &event);
        }
        // What a form draws last (the timeline's A2) does not sit on the window's edge (user 2026-11-16).
        egui::TopBottomPanel::bottom("qnc-desk-bottom-margin").exact_height(qnc_title_bar::bottom_margin()).show_separator_line(false).frame(qnc_ui_kit::desk_ground()).show(ctx, |_| {});
        egui::CentralPanel::default().frame(qnc_ui_kit::desk_ground()).show(ctx, |ui| {
            self.forms.draw(ui, !gated);
        });
        let answer = self.gate.as_mut().and_then(|gate| gate.show(ctx));
        if let Some(answer) = answer {
            self.answered(ctx, answer);
            ctx.request_repaint();
        }
        if qnc_user_gate::other_user_asked(ctx) {
            self.ask_user();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.read.elapsed() >= READ_EVERY {
            self.read_place();
        }
        ctx.request_repaint_after(LISTEN_EVERY);
        self.take_asked(ctx);
        self.show(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> ShortcutCatalog {
        ShortcutCatalog::from_json_str(CATALOG).unwrap()
    }

    /// The desktop with one item `item` after `events`.
    fn after(catalog: ShortcutCatalog, item: &str, events: Vec<egui::Event>) -> (App, Vec<egui::ViewportCommand>) {
        let items = vec![Item { action_id: item.into(), label: "One".into() }];
        let mut app = App::new(std::env::temp_dir(), catalog, items);
        app.place = Place::Left;
        let (ctx, mut commands) = (egui::Context::default(), Vec::new());
        for event in std::iter::once(None).chain(events.into_iter().map(Some)) {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0))), events: event.into_iter().collect(), ..Default::default() };
            let output = ctx.run(input, |ctx| app.show(ctx));
            commands.extend(output.viewport_output.into_values().flat_map(|viewport| viewport.commands));
        }
        (app, commands)
    }

    fn key(name: &str) -> Vec<egui::Event> {
        let key = egui::Key::from_name(name).unwrap();
        vec![egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: egui::Modifiers::CTRL }]
    }

    fn click(x: f32, y: f32) -> Vec<egui::Event> {
        let pos = egui::pos2(x, y);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        vec![egui::Event::PointerMoved(pos), press(true), press(false)]
    }

    #[test]
    fn a_key_and_a_click_call_the_same_action() {
        // A layout of the user; `play_pause` stands for the item's code, whose desktop scope a real item has.
        let mut keys = catalog();
        keys.presets.get_mut("default").unwrap().scopes.get_mut(SCOPE).unwrap().insert("play_pause".into(), Vec::new());
        let mine = r#"{"name":"Mine","base":"default","keys":{"window_minimize":[{"code":"KeyM","ctrl":true}],"play_pause":[{"code":"Digit1","ctrl":true}]}}"#;
        let keys = keys.with_layout(&qnc_keyboard_shortcut::KeyLayout::from_json("mine", mine).unwrap()).unwrap();
        let minimized = vec![egui::ViewportCommand::Minimized(true)];
        assert_eq!(after(keys.clone(), "play_pause", key("M")).1, minimized);
        assert_eq!(after(keys.clone(), "play_pause", click(1000.0 - qnc_style::size("header_icons.button_width") * 1.5, 15.0)).1, minimized);
        assert_eq!(after(keys.clone(), "play_pause", key("1")).0.chosen.as_deref(), Some("play_pause"));
        assert_eq!(after(keys.clone(), "play_pause", click(15.0, qnc_title_bar::height() + 15.0)).0.chosen.as_deref(), Some("play_pause"));
        let (app, commands) = after(keys, "play_pause", key("K"));
        assert!(app.chosen.is_none() && commands.is_empty(), "a key without a code does nothing");
    }

    #[test]
    fn every_item_of_the_navigation_has_its_code_in_the_catalog() {
        let catalog = catalog();
        for item in qnc_desk_navigation::items().unwrap() {
            assert!(catalog.actions.contains_key(&item.action_id), "{}", item.action_id);
        }
    }
}
