//! What every control of the kit shares: how a button answers a press, how a light fill sits on the dark
//! desktop, the check box and the filled block.

use eframe::egui::{self, Color32, Ui};

/// Fills the rest of a block with its background and gives that rect.
pub fn fill_block(ui: &mut Ui, background: Color32) -> egui::Rect {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, background);
    rect
}

/// A check box, quiet while not `enabled`: an empty square, filled with a tick when it is on.
pub fn check_box(ui: &mut Ui, checked: &mut bool, text: impl Into<egui::WidgetText>, enabled: bool) -> egui::Response {
    let on = *checked;
    let inside = ui.add_enabled_ui(enabled, |ui| {
        let side = qnc_style::size("controls.check_size");
        let words = text.into().into_galley(ui, None, (ui.available_width() - side - ui.spacing().icon_spacing).max(side), egui::TextStyle::Button);
        let gap = if words.is_empty() { 0.0 } else { ui.spacing().icon_spacing + words.size().x };
        let size = egui::vec2(side + gap, words.size().y.max(qnc_style::size("controls.chrome_control_height")));
        let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
        let square = egui::Rect::from_center_size(egui::pos2(rect.left() + side / 2.0, rect.center().y), egui::Vec2::splat(side));
        let rim = crate::common::thin(if on { "accent" } else if response.hovered() { "text" } else { "focus" });
        let fill = if on { crate::common::colour("accent") } else { Color32::TRANSPARENT };
        ui.painter().rect(square, crate::common::control_corner(), fill, rim, egui::StrokeKind::Inside);
        if on {
            tick_mark(ui.painter(), square);
        }
        ui.painter().galley(egui::pos2(rect.right() - words.size().x, rect.center().y - words.size().y / 2.0), words, crate::common::colour("text"));
        if response.clicked() {
            response.mark_changed();
        }
        response
    });
    let response = inside.inner;
    if response.clicked() {
        *checked = !on;
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, *checked, ""));
    response
}

/// The tick of a box that is on.
pub(crate) fn tick_mark(painter: &egui::Painter, square: egui::Rect) {
    let at = |x: f32, y: f32| square.min + square.size() * egui::vec2(x, y);
    let tick = egui::Stroke::new(qnc_style::size("line.strong"), crate::common::colour("bg"));
    painter.line(vec![at(0.22, 0.52), at(0.42, 0.72), at(0.78, 0.28)], tick);
}

/// The key under which a form's theme says whether buttons answer a press (QNC-AI: yes; QNC: no,
/// as before). `qnc-desktop-theme` sets it when it applies the theme.
pub const PRESS_FEEDBACK_KEY: &str = "qnc-press-feedback";

/// How long a button stays lit after a click.
const FLASH: f64 = 0.35;

/// A button that answers (user 2026-11-15: "dugme Dodaj izjavu nema nikakav pokazatelj da je
/// prihvatilo klik"): lighter under the pointer, lighter still while pressed, and lit for a moment
/// after the click, while the work it starts goes on. Only where the theme asks for it.
pub fn press_feedback(ui: &Ui, response: egui::Response) -> egui::Response {
    let on = ui.ctx().data(|data| data.get_temp::<bool>(egui::Id::new(PRESS_FEEDBACK_KEY))).unwrap_or(false);
    if !on || !response.enabled() {
        return response;
    }
    let now = ui.ctx().input(|input| input.time);
    let flash_id = response.id.with("qnc-press-flash");
    if response.clicked() {
        ui.ctx().data_mut(|data| data.insert_temp(flash_id, now));
    }
    let since = ui.ctx().data(|data| data.get_temp::<f64>(flash_id)).map(|at| now - at).filter(|since| *since < FLASH);
    let alpha = if let Some(since) = since {
        ui.ctx().request_repaint();
        (f64::from(qnc_style::size("state.flash")) * (1.0 - since / FLASH)) as u8
    } else if response.is_pointer_button_down_on() {
        qnc_style::size("state.pressed") as u8
    } else if response.hovered() {
        qnc_style::size("state.hover") as u8
    } else {
        0
    };
    if alpha > 0 {
        ui.painter().rect_filled(response.rect, crate::common::control_corner(), Color32::from_white_alpha(alpha));
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A button on the dark desktop (user 2026-11-16: "ova tema je tamna, na njoj ne smije biti
/// bijelih dugmadi"): a light fill is drawn as the dark of its own colour, that colour the text
/// and the frame; a dark or saturated fill (QNC's green) stays as it is with its text. Gives the
/// fill, the text and the frame.
pub fn on_dark(fill: Color32, text: Color32) -> (Color32, Color32, Option<Color32>) {
    let [r, g, b, _] = fill.to_array();
    let light = (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)) / 255.0;
    if light <= 0.65 {
        return (fill, text, None);
    }
    let dark = |value: u8| (f32::from(value) * 0.16).round() as u8;
    (Color32::from_rgb(dark(r), dark(g), dark(b)), fill, Some(fill))
}

#[cfg(test)]
mod on_dark_tests {
    use super::*;

    #[test]
    fn a_light_fill_turns_dark_with_its_colour_as_text_and_frame_a_dark_or_green_one_stays() {
        let grey = Color32::from_rgb(200, 201, 204);
        let (fill, text, frame) = on_dark(grey, Color32::WHITE);
        assert!(fill.r() < 40 && fill.g() < 40 && fill.b() < 40, "dark: {fill:?}");
        assert_eq!((text, frame), (grey, Some(grey)));
        let green = Color32::from_rgb(16, 185, 129);
        assert_eq!(on_dark(green, Color32::WHITE), (green, Color32::WHITE, None), "QNC's green stays");
    }
}
