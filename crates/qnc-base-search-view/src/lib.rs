//! The archive search over any QNC-AI window (user 2026-11-15: "pretragu bi dodao kao samostalnu kocku
//! koja bi se pozivala u obliku overlay prozora"). What it looks like is the board
//! `contracts/boards/search.board.json`; here it is opened, what is typed goes to the search
//! (`qnc-base-search`) and what was found goes back to the board.

use std::path::{Path, PathBuf};

use eframe::egui;
use qnc_base_search::{Hit, Search};
use qnc_ui_board::{Board, Entry, Tone, Values};
use qnc_wizard_text::{fill, text};

const BOARD: &str = include_str!("../../../contracts/boards/search.board.json");

/// The search: open or not, what is asked and what was found.
pub struct SearchOverlay {
    open: bool,
    asked: Option<String>,
    search: Search,
    board: Board,
    shown: Values,
}

impl Default for SearchOverlay {
    fn default() -> Self {
        Self { open: false, asked: None, search: Search::default(), board: Board::read(BOARD), shown: Values::default() }
    }
}

impl SearchOverlay {
    pub fn open(&mut self) {
        self.open = true;
        self.asked = None;
        self.shown.focus("query");
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows the search over `ctx` while open; the bases of `root` are searched as the user types.
    pub fn show(&mut self, ctx: &egui::Context, root: &Path) {
        if !self.open {
            return;
        }
        match self.search.poll() {
            Some(Ok(hits)) => {
                self.shown.say("error", "");
                self.shown.list("hits", hits.iter().map(entry).collect());
            }
            Some(Err(error)) => self.shown.say("error", error),
            None => {}
        }
        let query = self.shown.text("query").to_string();
        if self.asked.as_ref() != Some(&query) && !self.search.busy() {
            self.search.start(&PathBuf::from(root), &query);
            self.asked = Some(query);
        }
        if self.search.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        let found = match self.shown.entries("hits").len() {
            0 => text("search.none"),
            count => fill("search.found", &[("count", &count.to_string())]),
        };
        self.shown.say("found", found);
        let said = self.board.show_window(ctx, 0.0, &mut self.shown);
        if said.is_some_and(|said| said.code == "close") || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.open = false;
        }
    }
}

/// A base found, as the board lists it.
fn entry(hit: &Hit) -> Entry {
    let base = &hit.base;
    let mut lines = vec![(Tone::Heading, base.shown())];
    if !base.location.is_empty() {
        lines.push((Tone::Muted, fill("search.place", &[("place", &base.location)])));
    }
    if !base.description.is_empty() {
        lines.push((Tone::Plain, base.description.clone()));
    }
    if !hit.lines.is_empty() {
        lines.push((Tone::Small, hit.lines.join(" · ")));
    }
    Entry { lines, ..Default::default() }
}
