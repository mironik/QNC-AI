//! The title bar of every QNC-AI window (user 2026-11-15: "pretragu bi dodao kao samostalnu kocku
//! koja bi se pozivala u obliku overlay prozora, a link bi stavio u hederu prozora pored dugmadi
//! close, maximize, minimize; tu bi još dodao i ikonu postavki (zupčanik)"; chosen: QNC's own title
//! bar, in every QNC-AI window, the gear opens the existing Settings).
//!
//! A system title bar takes no buttons of an application, so the window is made without the system
//! frame ([`frameless`]) and this block draws the bar: the title on the left; on the right the
//! archive search (`qnc-base-search-view`, an overlay over the window), in the desktop the gear (Settings),
//! minimize and close (user 2026-12-28: without the button that maximizes). Dragging the bar moves the window, a double click maximizes it,
//! its edges resize it. The same on Windows, macOS and Linux.
//!
//! What stands in the bar is `contracts/boards/title-bar.board.json`, how it looks is the resources' and the
//! style's (`qnc-ui-kit`); here is what its codes do.
//!
//! A button is a system code of the catalog (`contracts/qnc-keyboard-shortcuts.json`, user
//! 2026-12-26: one action, called by a key, the mouse, a trackpad or a touch): a click only gives
//! the code, [`TitleBar::act`] does it, and a window that reads keys gives it the same codes.

use std::path::{Path, PathBuf};

use eframe::egui::{self, CursorIcon, Id, Pos2, Rect, ResizeDirection, Sense, ViewportCommand};
use qnc_base_search_view::SearchOverlay;
use qnc_action_event::ActionEvent;
use qnc_ui_kit::Icon;
use qnc_wizard_text::text;
use serde::Deserialize;

const BOARD: &str = include_str!("../../../contracts/boards/title-bar.board.json");

/// The height of the bar.
pub fn height() -> f32 {
    qnc_style::size("title_bar.height")
}

/// The margin under what a window draws.
pub fn bottom_margin() -> f32 {
    qnc_style::size("title_bar.bottom_margin")
}
/// How far inside the window's edge a press resizes it.
const EDGE: f32 = 6.0;

/// The viewport of a window without the system frame, for this bar.
pub fn frameless(viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
    viewport.with_decorations(false).with_resizable(true)
}

/// A button of the bar as its board has it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Button {
    sign: String,
    /// Its code in the catalog, and the text of its hint.
    code: String,
    hint: String,
    /// `signed`: not while the bar has only the buttons of the window; `desktop`: only the desktop's.
    when: Option<String>,
}

/// The buttons, left to right.
fn buttons() -> Vec<Button> {
    #[derive(Deserialize)]
    struct Bar {
        buttons: Vec<Button>,
    }
    serde_json::from_str::<Bar>(BOARD).unwrap_or_else(|error| panic!("contracts/boards/title-bar.board.json: {error}")).buttons
}

/// The codes of the bar.
pub const ARCHIVE_SEARCH_OPEN: &str = "archive_search_open";
pub const SETTINGS_OPEN: &str = "settings_open";
pub const WINDOW_MINIMIZE: &str = "window_minimize";
pub const WINDOW_MAXIMIZE: &str = "window_maximize";
pub const WINDOW_CLOSE: &str = "window_close";

/// The bar of one window.
pub struct TitleBar {
    title: String,
    root: PathBuf,
    search: SearchOverlay,
    /// The background work of the project, for the windows of the forms (`with_work`).
    work: Option<qnc_work_info::WorkInfo>,
    /// The editor of the style, opened by the hidden button before the title.
    style: qnc_form_look::StyleEditor,
    /// The gear stands only in the bar of the desktop (`with_settings`).
    settings: bool,
    /// Only the buttons of the window: nobody is signed in yet.
    only_window: bool,
    buttons: Vec<Button>,
}

impl TitleBar {
    pub fn new(title: impl Into<String>, root: impl Into<PathBuf>) -> Self {
        Self { title: title.into(), root: root.into(), search: SearchOverlay::default(), work: None, style: Default::default(), settings: false, only_window: false, buttons: buttons() }
    }

    /// The bar has the gear that opens Settings: the desktop only (user 2026-12-26: "samo naslovna
    /// traka desktopa ima zupcanik, druge nemaju").
    pub fn with_settings(mut self) -> Self {
        self.settings = true;
        self
    }

    /// The bar shows the background work of the active project: minimized in the bar, open under it
    /// (user 2026-11-16: "minimizirani wizard premjesti u header forme").
    pub fn with_work(mut self) -> Self {
        self.work = Some(qnc_work_info::WorkInfo::new(&self.root));
        self
    }

    /// Only the buttons of the window, without the search, the gear, the work and the style (nobody is
    /// signed in yet).
    pub fn set_only_window(&mut self, only: bool) {
        self.only_window = only;
    }

    /// The title from now on (the desktop names the form in it).
    pub fn set_title(&mut self, title: String) {
        self.title = title;
    }

    /// Draws the bar on top of the window (before its content) and does what was asked; then the
    /// archive search over the window when it is open.
    pub fn show(&mut self, ctx: &egui::Context) {
        self.show_with(ctx, |_, _| {});
    }

    /// The bar with something of the window's own between its title and its buttons (the roles of
    /// the shared desktop): `middle` draws in the place it is given.
    pub fn show_with(&mut self, ctx: &egui::Context, middle: impl FnOnce(&egui::Ui, Rect)) {
        let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
        if !maximized {
            resize_edges(ctx);
        }
        let mut pressed = None;
        let whole = !self.only_window;
        egui::TopBottomPanel::top("qnc-title-bar").exact_height(height()).frame(qnc_ui_kit::bar_ground()).show_separator_line(true).show(ctx, |ui| {
            let bar = ui.max_rect();
            let drag = ui.interact(bar, Id::new("qnc-title-bar-drag"), Sense::click_and_drag());
            if drag.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                pressed = Some(WINDOW_MAXIMIZE.to_string());
            }
            // A hidden button before the title opens and shuts the form's look editor (user
            // 2026-11-16: "skriveno dugme ispred naziva forme kojim bi se mogao pokrenuti editor").
            if qnc_ui_kit::bar_dot(ui, bar, whole) {
                qnc_form_look::ask_editor(ctx);
            }
            let title = qnc_ui_kit::bar_title(ui, bar, &self.title);
            let shown: Vec<&Button> = self
                .buttons
                .iter()
                .filter(|button| match button.when.as_deref() {
                    None => true,
                    Some("desktop") => whole && self.settings,
                    Some(_) => whole,
                })
                .collect();
            let mut left = bar.right();
            for (at, button) in shown.into_iter().rev().enumerate() {
                let icon = Icon::named(&button.sign).unwrap_or_else(|| panic!("contracts/boards/title-bar.board.json: no sign '{}'", button.sign));
                let place = qnc_ui_kit::bar_button_place(bar, at);
                left = place.left();
                if qnc_ui_kit::header_icon(ui, place, Id::new(("qnc-title-bar", at)), icon, button.code == WINDOW_CLOSE).on_hover_text(text(&button.hint)).clicked() {
                    pressed = Some(button.code.clone());
                }
            }
            let space = Rect::from_min_max(Pos2::new(title, bar.top()), Pos2::new(left, bar.bottom()));
            middle(ui, space);
            // The work's chip, left of the buttons.
            if let Some(work) = self.work.as_mut().filter(|_| whole) {
                work.header(ui, space);
            }
        });
        if let Some(work) = self.work.as_mut().filter(|_| whole) {
            work.overlay(ctx, height());
        }
        if let Some(code) = pressed {
            self.act(ctx, &ActionEvent::key(code));
        }
        self.search.show(ctx, &self.root);
        self.style.show(ctx, &self.root);
        // The panels the user moved are kept once the mouse lets them go.
        if !ctx.input(|input| input.pointer.any_down()) {
            qnc_style::keep_panels(&self.root);
        }
        if !maximized {
            qnc_ui_kit::window_line(ctx);
        }
    }

    /// Does an action of the bar, whatever device it came from; false when it is not the bar's.
    /// Settings is only the bar's that has the gear.
    pub fn act(&mut self, ctx: &egui::Context, event: &ActionEvent) -> bool {
        match event.action_id.as_str() {
            WINDOW_CLOSE => ctx.send_viewport_cmd(ViewportCommand::Close),
            WINDOW_MAXIMIZE => ctx.send_viewport_cmd(ViewportCommand::Maximized(!ctx.input(|input| input.viewport().maximized.unwrap_or(false)))),
            WINDOW_MINIMIZE => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
            ARCHIVE_SEARCH_OPEN if !self.only_window => self.search.open(),
            SETTINGS_OPEN if self.settings && !self.only_window => open_settings(&self.root),
            _ => return false,
        }
        true
    }
}

/// QNC-AI Settings, the program beside this one.
fn open_settings(root: &Path) {
    let line = match qnc_ai_open::open(root, "qnc-ai-settings") {
        Ok(program) => format!("title-bar settings opened {}", program.display()),
        Err(error) => format!("title-bar settings not opened: {error}"),
    };
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line);
}

/// The edges of a window without the system frame resize it, as a system window's do.
fn resize_edges(ctx: &egui::Context) {
    let Some(pointer) = ctx.input(|input| input.pointer.hover_pos()) else { return };
    let screen = ctx.screen_rect();
    let (left, right) = (pointer.x <= screen.left() + EDGE, pointer.x >= screen.right() - EDGE);
    let (top, bottom) = (pointer.y <= screen.top() + EDGE, pointer.y >= screen.bottom() - EDGE);
    let direction = match (left, right, top, bottom) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::West,
        (_, true, ..) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        (.., true) => ResizeDirection::South,
        _ => return,
    };
    ctx.set_cursor_icon(match direction {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|input| input.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

/// An app in a window with this bar: the bar first, then the app below it.
pub struct Framed<A> {
    pub bar: TitleBar,
    pub app: A,
}

impl<A: eframe::App> eframe::App for Framed<A> {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.bar.show(ctx);
        // A margin at the bottom of the window: what the form draws last (the timeline's A2) does
        // not sit on the window's edge (user 2026-11-16: "A2 djelomično izlazi s ekrana, dodaj na
        // dnu ekrana marginu tako da timeline nije na dnu").
        egui::TopBottomPanel::bottom("qnc-window-bottom-margin")
            .exact_height(bottom_margin())
            .resizable(false)
            .show_separator_line(false)
            .frame(qnc_ui_kit::desk_ground())
            .show(ctx, |_| {});
        self.app.update(ctx, frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the window was told to do by `code` in a bar with or without the gear.
    fn told(settings: bool, code: &str) -> (bool, Vec<ViewportCommand>) {
        let mut bar = TitleBar::new("QNC", ".");
        bar.settings = settings;
        let ctx = egui::Context::default();
        let mut taken = false;
        let output = ctx.run(egui::RawInput::default(), |ctx| taken = bar.act(ctx, &ActionEvent::key(code)));
        (taken, output.viewport_output.into_values().flat_map(|viewport| viewport.commands).collect())
    }

    #[test]
    fn the_bar_does_its_codes_and_leaves_the_others() {
        assert_eq!(told(false, WINDOW_CLOSE), (true, vec![ViewportCommand::Close]));
        assert_eq!(told(false, WINDOW_MAXIMIZE), (true, vec![ViewportCommand::Maximized(true)]));
        assert_eq!(told(false, WINDOW_MINIMIZE), (true, vec![ViewportCommand::Minimized(true)]));
        assert_eq!(told(false, "play_pause"), (false, vec![]));
        assert!(!told(false, SETTINGS_OPEN).0, "a bar without the gear does not open Settings");
    }

    #[test]
    fn every_button_has_its_code_in_the_catalog() {
        let catalog: serde_json::Value = serde_json::from_str(include_str!("../../../contracts/qnc-keyboard-shortcuts.json")).unwrap();
        for button in buttons() {
            assert!(catalog["actions"].get(&button.code).is_some(), "{}", button.code);
        }
    }
}
