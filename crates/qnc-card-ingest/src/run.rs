//! The ingest of a card or a folder without a window (user 2026-12-01: "sve od pocetka trebaju
//! raditi radnici... forma ne radi nista, ona je samo UI"): the card is read into its base and its
//! clips handed to the import, the card goes out once it is copied, and when the clips are copied
//! and transcribed Breaking news opens its form and the base gets its card index. Then this run
//! ends; the background worker does the rest. The Wizard's window only shows how far it is
//! (`Viewer`) and may be closed at any time.

use std::path::Path;
use std::time::Duration;

use crate::{out::CardOut, CardIngest, Phase};

/// What is ingested.
#[derive(Debug, Clone, Default)]
pub struct RunAsk {
    /// The one card (its volume serial); none: a folder.
    pub card: Option<String>,
    /// The folder or card given by its uri.
    pub folder_uri: Option<String>,
    /// The folder as the user's browser showed it.
    pub folder_label: Option<String>,
    /// A base cancelled and kept goes on: what was stopped runs again (user 2026-11-17).
    pub goes_on: bool,
}

/// The signal the window gives the run of the base `base` when the user cancels.
pub fn cancel_signal(base: &str) -> String {
    format!("QNC-AI-card-ingest-cancel-{base}")
}

/// The signal the run of the base `base` gives its window when the clips are copied and
/// transcribed: the window closes.
pub fn ready_signal(base: &str) -> String {
    format!("QNC-AI-card-ingest-ready-{base}")
}

fn is_base(root: &Path, id: &str) -> bool {
    !id.is_empty() && qnc_ingest_base::by_id(root, id).is_ok()
}

/// Runs the ingest in the base `base` this program is given, until it is handed to the worker.
/// `cancelled`: the user cancelled in the window; `ready`: told once the clips are copied and
/// transcribed.
pub fn run(root: &Path, base: &str, ask: &RunAsk, cancelled: &dyn Fn() -> bool, ready: &dyn Fn()) -> Result<(), String> {
    if ask.goes_on {
        match crate::resume_all(root) {
            Ok(()) => crate::log(format!("card-ingest-run base {base} goes on: nothing stopped")),
            Err(error) => crate::log(format!("card-ingest-run base {base} goes on, stops not cleared: {error}")),
        }
    }
    let ingest = match &ask.folder_uri {
        Some(uri) => CardIngest::start_folder_at(root, uri)?.labelled(ask.folder_label.clone()),
        None => CardIngest::start(root)?,
    };
    let mut ingest = match &ask.card {
        Some(serial) => ingest.only_card(serial),
        None => ingest,
    };
    let mut out = CardOut::new(ask.card.clone(), ask.card.is_some() && crate::out::free_when_imported(root, base));
    let mut last = None;
    let mut cancel = false;
    loop {
        let status = ingest.poll();
        let progress = status.progress;
        if progress.left {
            crate::log(format!("card-ingest-run base {base} is no longer its own: ends"));
            return Ok(());
        }
        if last != Some(status.phase) {
            crate::log(format!("card-ingest-run {:?} {:?} cameras={:?}", status.phase, progress, status.cameras));
            last = Some(status.phase);
        }
        // The user cancelled: the card goes out (tried again while the stopping work has it open).
        if !cancel && cancelled() {
            cancel = true;
            crate::log(format!("card-ingest-run base {base} cancelled by the user"));
            out.start("cancel");
        }
        let over = out.over();
        if cancel {
            if over {
                return Ok(());
            }
        } else {
            // The older clips on the card are asked about: it stays in and the run goes on until the answer.
            let older = ingest.older_waits();
            if !older {
                out.imported(progress.clips, progress.imported, progress.failed);
            }
            let copied = !older && progress.clips > 0 && progress.imported > 0 && progress.imported + progress.failed >= progress.clips;
            if copied && progress.heard() && matches!(status.phase, Phase::Making | Phase::Done) && (out.settled() || progress.failed > 0) {
                // Breaking news on this computer (the tray's setting): its form opens on the
                // card's base, which becomes the active project; its header shows the work left.
                let breaking = qnc_tray_mode::read(root).ok().flatten().filter(|mode| matches!(mode, qnc_tray_mode::Mode::Local { work: qnc_tray_mode::Work::BreakingNews }));
                if let Some((form, _)) = breaking.filter(|_| is_base(root, base)).and_then(qnc_tray_mode::Mode::opens) {
                    match qnc_ingest_base::open(root, base).and_then(|_| qnc_ai_open::open(root, form)) {
                        Ok(_) => crate::log(format!("card-ingest-run breaking news: {form}")),
                        Err(error) => crate::log(format!("card-ingest-run breaking news: {form} not opened: {error}")),
                    }
                }
                // The base gets its card index: QNC reads it as a card (user 2026-11-15).
                if is_base(root, base) {
                    match qnc_ingest_base::write_card_index(root, base) {
                        Ok(clips) => crate::log(format!("card-ingest-run card index of {base}: {clips} clips")),
                        Err(error) => crate::log(format!("card-ingest-run card index of {base} not written: {error}")),
                    }
                }
                crate::log(format!("card-ingest-run copied and transcribed: ends, the worker goes on {progress:?}"));
                ready();
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
