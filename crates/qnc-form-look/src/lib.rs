//! The look of a form over the style (`qnc-style`; user 2026-12-26: colours and the sizes of windows
//! and elements are style, not functions). A form asks its sizes by key: they are the group of the
//! style that has the form's name; a key the style lacks is an error when the form starts.
//!
//! Editing (user 2026-11-16: "daj mi editor za svaku formu pa cu to napraviti sam"; "zasto ne
//! vucenjem ili select pa strelicama") is one for every window: the hidden button before the title
//! opens the small window of the style ([`StyleEditor`]). While it is open every part a form marks (a
//! margin, a gap, a title, a column edge) shows a faint frame under the mouse; a click takes it
//! (red), dragging it or the arrows move it (Shift: ten steps), Esc lets it go. Everything the style
//! says stands in the small window by name, and is written on Save.

mod editor;

use std::path::Path;

use eframe::egui;

pub use editor::{about, ask_editor, editing, StyleEditor};
use editor::{change, step, take, taken};

/// Which way a marked part grows: dragging or the arrow that way makes its value bigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grows {
    Right,
    Left,
    Down,
    Up,
}

impl Grows {
    fn along(self, delta: egui::Vec2) -> f32 {
        match self {
            Grows::Right => delta.x,
            Grows::Left => -delta.x,
            Grows::Down => delta.y,
            Grows::Up => -delta.y,
        }
    }
}

/// The look of one form.
pub struct FormLook {
    /// The group of the style that is this form's.
    group: String,
    sized: std::cell::Cell<Option<egui::Vec2>>,
    /// The widest window the form's lines have needed so far ([`FormLook::room_for`]).
    widest: std::cell::Cell<f32>,
}

impl FormLook {
    /// The look of `form`; every key in `keys` must be in the style.
    pub fn load(root: &Path, form: &str, keys: &[&str]) -> Result<Self, String> {
        let look = Self { group: form.replace('-', "_"), sized: std::cell::Cell::new(None), widest: std::cell::Cell::new(0.0) };
        if let Some(missing) = keys.iter().find(|key| !look.has(key)) {
            return Err(format!("{} has no {}", qnc_style::FILE, look.name(missing)));
        }
        editor::open_as_set(root);
        about(&[&look.group]);
        Ok(look)
    }

    /// The name `key` of this form has in the style.
    fn name(&self, key: &str) -> String {
        format!("{}.{key}", self.group)
    }

    /// The value of `key` (checked present when read).
    pub fn get(&self, key: &str) -> f32 {
        qnc_style::size(&self.name(key))
    }

    /// Whether the style is being edited.
    pub fn editing(&self) -> bool {
        editing()
    }

    /// Whether the look has `key`.
    pub fn has(&self, key: &str) -> bool {
        qnc_style::has(&self.name(key))
    }

    /// Lays the form's own parts into its layout (Settings and Projects draw the same blocks, each in
    /// its own sizes).
    pub fn dress(&self, layout: &mut serde_json::Value) {
        let parts = qnc_style::part(&self.group);
        for part in parts.as_object().into_iter().flatten().filter(|(_, part)| part.is_object()).map(|(name, _)| name) {
            qnc_style::dress(&mut layout[part.as_str()], &self.name(part));
        }
    }

    /// A part of the form drawn over `rect` whose size is `key`, growing `grows`. While editing it
    /// can be taken with a click and moved by dragging or with the arrows.
    pub fn mark(&self, ui: &egui::Ui, rect: egui::Rect, key: &str, grows: Grows) {
        if !editing() || !rect.is_positive() {
            return;
        }
        // A thin part (a gap of a few pixels) is still easy to hit.
        let name = self.name(key);
        let hit = rect.expand2(egui::vec2(if rect.width() < 6.0 { 3.0 } else { 0.0 }, if rect.height() < 6.0 { 3.0 } else { 0.0 }));
        let response = ui.interact(hit, ui.id().with(("qnc-form-look-mark", key, rect.min.x as i32, rect.min.y as i32)), egui::Sense::click_and_drag());
        let taken = taken().as_deref() == Some(name.as_str());
        if response.clicked() || response.drag_started() {
            take(Some(name.clone()));
        }
        if response.dragged() {
            change(&name, grows.along(response.drag_delta()), false);
        }
        if response.drag_stopped() {
            change(&name, 0.0, true);
        }
        if taken {
            let step = step(&name) * if ui.input(|input| input.modifiers.shift) { 10.0 } else { 1.0 };
            let (more, less) = match grows {
                Grows::Right => (egui::Key::ArrowRight, egui::Key::ArrowLeft),
                Grows::Left => (egui::Key::ArrowLeft, egui::Key::ArrowRight),
                Grows::Down => (egui::Key::ArrowDown, egui::Key::ArrowUp),
                Grows::Up => (egui::Key::ArrowUp, egui::Key::ArrowDown),
            };
            let (up, down) = ui.input_mut(|input| (input.count_and_consume_key(egui::Modifiers::NONE, more) + input.count_and_consume_key(egui::Modifiers::SHIFT, more), input.count_and_consume_key(egui::Modifiers::NONE, less) + input.count_and_consume_key(egui::Modifiers::SHIFT, less)));
            if up + down > 0 {
                change(&name, step * (up as f32 - down as f32), true);
            }
            if ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                take(None);
            }
        }
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("qnc-form-look-marks")));
        let red = qnc_desktop_theme::danger();
        if taken {
            painter.rect_filled(rect, 0.0, red.gamma_multiply(0.25));
            painter.rect_stroke(rect, 0.0, egui::Stroke::new(qnc_style::size("line.medium"), red), egui::StrokeKind::Inside);
            let label = format!("{}  {}", editor::label(&name), qnc_style::size(&name));
            painter.text(rect.left_top() + egui::vec2(2.0, -2.0), egui::Align2::LEFT_BOTTOM, label, egui::FontId::proportional(qnc_style::size("text.note")), red);
        } else if response.hovered() {
            painter.rect_stroke(rect, 0.0, egui::Stroke::new(qnc_style::size("line.thin"), red.gamma_multiply(0.7)), egui::StrokeKind::Inside);
        }
    }

    /// The window's size as the look says (`window_width`, `window_height`), given to the window
    /// when it changed; `extra` is what the window adds above its content (a title bar).
    pub fn window(&self, ctx: &egui::Context, extra: f32) {
        self.window_of(ctx, extra, ("window_width", "window_height"));
    }

    /// The window's size from the look's values `width` and `height` (a form whose window has
    /// another size while it shows another thing, user 2026-11-22: the folder chooser).
    pub fn window_of(&self, ctx: &egui::Context, extra: f32, (width, height): (&str, &str)) {
        let mut size = egui::vec2(self.get(width), self.get(height));
        if width == "window_width" {
            size.x = size.x.max(self.widest.get());
        }
        if self.sized.get() != Some(size) {
            self.sized.set(Some(size));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size + egui::vec2(0.0, extra)));
        }
    }

    /// Room for a line `width` wide from the left edge of `ui`: a window too narrow for it grows
    /// (at most to the screen's width) and never shrinks back while it is open (user 2026-12-25:
    /// "samo se proširuje, ne vraća se ako je tekst kraći"). [`FormLook::window`] gives the size.
    pub fn room_for(&self, ui: &egui::Ui, width: f32) {
        let around = ui.ctx().screen_rect().width() - ui.max_rect().width();
        let most = ui.ctx().input(|input| input.viewport().monitor_size).map_or(f32::INFINITY, |monitor| monitor.x);
        let needed = (around + width).ceil().min(most);
        if needed > self.widest.get() {
            self.widest.set(needed);
            if needed > self.get("window_width") {
                ui.ctx().request_repaint();
            }
        }
    }

    /// A text on one line, never wrapped; the window gets the room it needs.
    pub fn line(&self, ui: &mut egui::Ui, text: egui::RichText) -> egui::Response {
        let text = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body);
        self.room_for(ui, text.size().x);
        ui.add(egui::Label::new(text).extend())
    }

    /// The form's body in a panel of colour `fill` with the look's four margins (`margin_left`,
    /// `margin_right`, `margin_top`, `margin_bottom`), each moved where it is.
    pub fn panel<R>(&self, ctx: &egui::Context, fill: egui::Color32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let (left, right, top, bottom) = (self.get("margin_left"), self.get("margin_right"), self.get("margin_top"), self.get("margin_bottom"));
        let margin = egui::Margin { left: left.round() as i8, right: right.round() as i8, top: top.round() as i8, bottom: bottom.round() as i8 };
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(fill).inner_margin(margin))
            .show(ctx, |ui| {
                let inner = ui.max_rect();
                let (xs, ys) = (inner.left() - left..=inner.right() + right, inner.top() - top..=inner.bottom() + bottom);
                self.mark(ui, egui::Rect::from_x_y_ranges(inner.left() - left..=inner.left(), ys.clone()), "margin_left", Grows::Right);
                self.mark(ui, egui::Rect::from_x_y_ranges(inner.right()..=inner.right() + right, ys), "margin_right", Grows::Left);
                self.mark(ui, egui::Rect::from_x_y_ranges(xs.clone(), inner.top() - top..=inner.top()), "margin_top", Grows::Down);
                self.mark(ui, egui::Rect::from_x_y_ranges(xs, inner.bottom()..=inner.bottom() + bottom), "margin_bottom", Grows::Up);
                add(ui)
            })
            .inner
    }

    /// A gap of `key` (going down), marked.
    pub fn space(&self, ui: &mut egui::Ui, key: &str) {
        let top = ui.cursor().top();
        ui.add_space(self.get(key));
        let rect = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.cursor().top());
        self.mark(ui, rect, key, Grows::Down);
    }

}
