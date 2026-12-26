//! The title bar of every QNC-AI window (user 2026-11-15: "pretragu bi dodao kao samostalnu kocku
//! koja bi se pozivala u obliku overlay prozora, a link bi stavio u hederu prozora pored dugmadi
//! close, maximize, minimize; tu bi još dodao i ikonu postavki (zupčanik)"; chosen: QNC's own title
//! bar, in every QNC-AI window, the gear opens the existing Settings).
//!
//! A system title bar takes no buttons of an application, so the window is made without the system
//! frame ([`frameless`]) and this block draws the bar: the title on the left; on the right the
//! archive search (`qnc-base-search-view`, an overlay over the window), in the desktop the gear (Settings),
//! minimize, maximize and close. Dragging the bar moves the window, a double click maximizes it,
//! its edges resize it. The same on Windows, macOS and Linux.
//!
//! The look of the bar and of the line round the window is `colors.window` of the one look
//! (`qnc-desktop-theme`): no window has its own.
//!
//! A button is a system code of the catalog (`contracts/qnc-keyboard-shortcuts.json`, user
//! 2026-12-26: one action, called by a key, the mouse, a trackpad or a touch): a click only gives
//! the code, [`TitleBar::act`] does it, and a window that reads keys gives it the same codes.

use std::path::{Path, PathBuf};

use eframe::egui::{self, CursorIcon, Pos2, Rect, ResizeDirection, Sense, Stroke, Vec2, ViewportCommand};
use qnc_base_search_view::SearchOverlay;
use qnc_action_event::ActionEvent;
use qnc_desktop_theme::rgb;
use qnc_wizard_text::text;

/// The height of the bar.
pub fn height() -> f32 {
    qnc_style::size("title_bar.height")
}

/// The margin under what a window draws.
pub fn bottom_margin() -> f32 {
    qnc_style::size("title_bar.bottom_margin")
}
/// The width of each button of the bar.
fn style_button() -> f32 {
    qnc_style::size("title_bar.button_width")
}
/// How far inside the window's edge a press resizes it.
const EDGE: f32 = 6.0;

/// The viewport of a window without the system frame, for this bar.
pub fn frameless(viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
    viewport.with_decorations(false).with_resizable(true)
}

/// What the bar was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Search,
    Settings,
    Minimize,
    Maximize,
    Close,
}

impl Button {
    /// Its code in the catalog.
    fn code(self) -> &'static str {
        match self {
            Button::Search => ARCHIVE_SEARCH_OPEN,
            Button::Settings => SETTINGS_OPEN,
            Button::Minimize => WINDOW_MINIMIZE,
            Button::Maximize => WINDOW_MAXIMIZE,
            Button::Close => WINDOW_CLOSE,
        }
    }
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
}

impl TitleBar {
    pub fn new(title: impl Into<String>, root: impl Into<PathBuf>) -> Self {
        Self { title: title.into(), root: root.into(), search: SearchOverlay::default(), work: None, style: Default::default(), settings: false }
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
        let window = &qnc_desktop_theme::shell().colors.window;
        egui::TopBottomPanel::top("qnc-title-bar")
            .exact_height(height())
            .frame(egui::Frame::NONE.fill(rgb(window.title_bar)))
            .show_separator_line(true)
            .show(ctx, |ui| {
                let bar = ui.max_rect();
                let drag = ui.interact(bar, egui::Id::new("qnc-title-bar-drag"), Sense::click_and_drag());
                if drag.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    pressed = Some(Button::Maximize);
                }
                let colour = ui.visuals().text_color();
                // A hidden button before the title opens and shuts the form's look editor (user
                // 2026-11-16: "skriveno dugme ispred naziva forme kojim bi se mogao pokrenuti editor");
                // a faint dot shows it only under the mouse.
                let hidden = Rect::from_min_size(bar.left_top(), Vec2::new(12.0, bar.height()));
                let look = ui.interact(hidden, egui::Id::new("qnc-title-bar-look"), Sense::click());
                if look.hovered() {
                    ui.painter().circle_filled(hidden.center(), 2.5, ui.visuals().weak_text_color());
                }
                if look.clicked() {
                    qnc_form_look::ask_editor(ctx);
                }
                let title = ui.painter().text(Pos2::new(bar.left() + 14.0, bar.center().y), egui::Align2::LEFT_CENTER, &self.title, egui::FontId::proportional(qnc_style::size("text.normal")), colour);
                let mut buttons = vec![
                    (Button::Close, "title.close"),
                    (Button::Maximize, "title.maximize"),
                    (Button::Minimize, "title.minimize"),
                    (Button::Settings, "title.settings"),
                    (Button::Search, "title.search"),
                ];
                buttons.retain(|(button, _)| *button != Button::Settings || self.settings);
                let taken = style_button() * buttons.len() as f32;
                middle(ui, Rect::from_min_max(Pos2::new(title.right() + 14.0, bar.top()), Pos2::new(bar.right() - taken, bar.bottom())));
                for (at, (button, tip)) in buttons.into_iter().enumerate() {
                    let rect = Rect::from_min_size(Pos2::new(bar.right() - style_button() * (at as f32 + 1.0), bar.top()), Vec2::new(style_button(), bar.height()));
                    let response = ui.interact(rect, egui::Id::new(("qnc-title-bar", at)), Sense::click()).on_hover_text(text(tip));
                    let hovered = response.hovered();
                    if hovered {
                        let fill = if button == Button::Close { rgb(window.close_hover) } else { ui.visuals().widgets.hovered.weak_bg_fill };
                        ui.painter().rect_filled(rect, 0.0, fill);
                    }
                    let stroke = Stroke::new(qnc_style::size("line.icon"), if hovered && button == Button::Close { rgb(window.close_mark) } else { colour });
                    paint_icon(ui.painter(), rect.center(), button, maximized, stroke);
                    if response.clicked() {
                        pressed = Some(button);
                    }
                }
                // The work's chip, left of the buttons.
                if let Some(work) = &mut self.work {
                    let space = Rect::from_min_max(bar.min, Pos2::new(bar.right() - taken, bar.bottom()));
                    work.header(ui, space);
                }
            });
        if let Some(work) = &mut self.work {
            work.overlay(ctx, height());
        }
        if let Some(button) = pressed {
            self.act(ctx, &ActionEvent::key(button.code()));
        }
        self.search.show(ctx, &self.root);
        self.style.show(ctx, &self.root);
        // The panels the user moved are kept once the mouse lets them go.
        if !ctx.input(|input| input.pointer.any_down()) {
            qnc_style::keep_panels(&self.root);
        }
        if !maximized {
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("qnc-window-border")));
            painter.rect_stroke(ctx.screen_rect(), 0.0, Stroke::new(window.border_width, rgb(window.border)), egui::StrokeKind::Inside);
        }
    }

    /// Does an action of the bar, whatever device it came from; false when it is not the bar's.
    /// Settings is only the bar's that has the gear.
    pub fn act(&mut self, ctx: &egui::Context, event: &ActionEvent) -> bool {
        match event.action_id.as_str() {
            WINDOW_CLOSE => ctx.send_viewport_cmd(ViewportCommand::Close),
            WINDOW_MAXIMIZE => ctx.send_viewport_cmd(ViewportCommand::Maximized(!ctx.input(|input| input.viewport().maximized.unwrap_or(false)))),
            WINDOW_MINIMIZE => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
            ARCHIVE_SEARCH_OPEN => self.search.open(),
            SETTINGS_OPEN if self.settings => open_settings(&self.root),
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

/// The icon of a button, drawn in lines (the same on every system and font).
fn paint_icon(painter: &egui::Painter, centre: Pos2, button: Button, maximized: bool, stroke: Stroke) {
    let at = |x: f32, y: f32| centre + Vec2::new(x, y);
    match button {
        Button::Close => {
            painter.line_segment([at(-5.0, -5.0), at(5.0, 5.0)], stroke);
            painter.line_segment([at(-5.0, 5.0), at(5.0, -5.0)], stroke);
        }
        Button::Maximize if maximized => {
            painter.rect_stroke(Rect::from_min_max(at(-5.0, -3.0), at(3.0, 5.0)), 0.0, stroke, egui::StrokeKind::Middle);
            painter.line_segment([at(-3.0, -5.0), at(5.0, -5.0)], stroke);
            painter.line_segment([at(5.0, -5.0), at(5.0, 3.0)], stroke);
        }
        Button::Maximize => {
            painter.rect_stroke(Rect::from_min_max(at(-5.0, -5.0), at(5.0, 5.0)), 0.0, stroke, egui::StrokeKind::Middle);
        }
        Button::Minimize => {
            painter.line_segment([at(-5.0, 0.0), at(5.0, 0.0)], stroke);
        }
        Button::Search => {
            painter.circle_stroke(at(-1.5, -1.5), 4.5, stroke);
            painter.line_segment([at(1.8, 1.8), at(6.0, 6.0)], stroke);
        }
        Button::Settings => {
            painter.circle_stroke(centre, 2.5, stroke);
            painter.circle_stroke(centre, 5.5, stroke);
            for tooth in 0..8 {
                let angle = tooth as f32 * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = angle.sin_cos();
                painter.line_segment([at(cos * 5.5, sin * 5.5), at(cos * 7.5, sin * 7.5)], stroke);
            }
        }
    }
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
            .frame(egui::Frame::NONE.fill(ctx.style().visuals.panel_fill))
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
        for button in [Button::Search, Button::Settings, Button::Minimize, Button::Maximize, Button::Close] {
            assert!(catalog["actions"].get(button.code()).is_some(), "{}", button.code());
        }
    }
}
