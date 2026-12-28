//! The background work of the active project in a window's bar (user 2026-11-16: "ne prikazuj
//! u polju prijepisa fajlove, možeš kreirati info prozor kao što ima wizard"; "treba izgled kao
//! wizard, da korisnik može isključiti neke korake"; "dodaj dugme minimize"; "minimizirani wizard
//! premjesti u header forme"). What it looks like is the board `contracts/boards/work.board.json`: how many
//! clips, one bar per function the project has on, each with the cross that stops it. Minimized, it is a
//! chip in the bar with how far the work is in all; a click opens it. Gone once everything is done.
//! Whether it is minimized is a choice of this window's view, not kept anywhere.

use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::{self, Rect};
use qnc_ui_board::{Board, Entry, Tone, Values};
use qnc_wizard_text::{fill, text};
use qnc_work_progress::{Follower, Progress};

const BOARD: &str = include_str!("../../../contracts/boards/work.board.json");

pub struct WorkInfo {
    root: PathBuf,
    follower: Option<Follower>,
    minimized: bool,
    board: Board,
}

impl WorkInfo {
    pub fn new(root: &Path) -> Self {
        // It opens minimized, a chip in the header (user 2026-11-19: "Rad u pozadini otvaraj
        // minimiziran"); a click opens it.
        Self { root: root.to_path_buf(), follower: None, minimized: true, board: Board::read(BOARD) }
    }

    /// What is done now, while something is left to do.
    fn running(&mut self) -> Option<Progress> {
        let follower = self.follower.get_or_insert_with(|| Follower::start(&self.root));
        follower.poll();
        follower.last().copied().filter(|work| work.clips > 0 && !work.complete())
    }

    /// The chip in the bar, at the right of `space` (when minimized); reads what is done.
    pub fn header(&mut self, ui: &mut egui::Ui, space: Rect) {
        let Some(progress) = self.running() else { return };
        ui.ctx().request_repaint_after(Duration::from_millis(500));
        if !self.minimized {
            return;
        }
        let share = share_done(&progress);
        let line = format!("{}  {:.0} %", text("work.title"), share * 100.0);
        if qnc_ui_kit::chip(ui, space, egui::Id::new("qnc-work-info-chip"), &line, share).on_hover_text(text("work.restore")).clicked() {
            self.minimized = false;
        }
    }

    /// The open board under the bar (`top`, the bar's bottom), at the window's right.
    pub fn overlay(&mut self, ctx: &egui::Context, top: f32) {
        if self.minimized {
            return;
        }
        let Some(progress) = self.follower.as_ref().and_then(Follower::last).copied().filter(|work| work.clips > 0 && !work.complete()) else { return };
        let Some(said) = self.board.show_window(ctx, top, &mut shown(&progress)) else { return };
        match said.code.as_str() {
            "minimize" => self.minimized = true,
            "stop" => {
                if let Some(bar) = progress.bars().into_iter().find(|bar| Some(bar.function) == said.entry.as_deref()) {
                    qnc_work_progress::stop(&self.root, bar.function);
                }
            }
            _ => {}
        }
    }
}

/// The work as the board shows it.
pub fn shown(progress: &Progress) -> Values {
    let mut shown = Values::default();
    shown.say("clips", fill("card_ingest.clips", &[("clips", &progress.clips.to_string())]));
    if progress.failed > 0 {
        shown.say("failed", fill("card_ingest.failed", &[("failed", &progress.failed.to_string())]));
    }
    let clips = progress.clips.to_string();
    let entry = |bar: &qnc_work_progress::Bar| Entry {
        code: bar.function.into(),
        lines: vec![(Tone::Plain, text(bar.text))],
        share: bar.done as f32 / progress.clips.max(1) as f32,
        count: if bar.stopped { fill("card_ingest.stopped", &[("done", &bar.done.to_string()), ("clips", &clips)]) } else { format!("{} / {clips}", bar.done) },
        stopped: bar.stopped,
        stops: !bar.stopped && bar.done < progress.clips,
        ..Default::default()
    };
    shown.list("works", progress.bars().iter().map(entry).collect());
    shown
}

/// How much of the work is done in all: of every bar the project has on, the clips done (a stopped
/// function counts as done).
pub fn share_done(progress: &Progress) -> f32 {
    let bars = progress.bars();
    let all = (bars.len() * progress.clips).max(1);
    let done: usize = bars.iter().map(|bar| if bar.stopped { progress.clips } else { bar.done.min(progress.clips) }).sum();
    done as f32 / all as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_done_counts_a_stopped_function_as_done() {
        let mut progress = Progress { clips: 4, imported: 4, posters: 2, ..Default::default() };
        assert!((share_done(&progress) - 0.75).abs() < 1e-6);
        progress.stopped = 1 << 1; // posters, second of qnc_stopped_work::ALL
        assert!((share_done(&progress) - 1.0).abs() < 1e-6);
    }
}
