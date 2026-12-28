//! A number: changed by steps, or drawn along a line.

use eframe::egui::{self, pos2, Rect, Response, Sense, StrokeKind, Ui, Vec2};

use crate::common::{colour, control_corner, thin};

/// Less, the number as it is said, more. Gives the step pressed (-1 or 1).
pub fn stepper(ui: &mut Ui, shown: &str) -> Option<i32> {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = qnc_style::size("space.tight");
        let less = crate::button(ui, "-", true, false).clicked();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(qnc_style::size("buttons.standard_action_button_width"), qnc_style::size("controls.chrome_control_height")), Sense::hover());
        ui.painter().rect(rect, control_corner(), colour("field"), thin("border"), StrokeKind::Inside);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, shown, crate::common::letters(), colour("text"));
        let more = crate::button(ui, "+", true, false).clicked();
        if less { Some(-1) } else { more.then_some(1) }
    })
    .inner
}

/// A share (0 to 1) drawn along a line; the response says when it changed.
pub fn slider(ui: &mut Ui, share: &mut f32) -> Response {
    let height = qnc_style::size("controls.chrome_control_height");
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click_and_drag());
    let grip = qnc_style::size("space.normal");
    let line = rect.shrink2(Vec2::new(grip / 2.0, 0.0));
    if let Some(pointer) = response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on() || response.clicked()) {
        let to = ((pointer.x - line.left()) / line.width()).clamp(0.0, 1.0);
        if to != *share {
            *share = to;
            response.mark_changed();
        }
    }
    let at = egui::lerp(line.x_range(), share.clamp(0.0, 1.0));
    let bar = |from: f32, to: f32, ink: &str| ui.painter().rect_filled(Rect::from_center_size(pos2((from + to) / 2.0, rect.center().y), Vec2::new(to - from, qnc_style::size("progress.thin"))), 0.0, colour(ink));
    bar(line.left(), line.right(), "raised");
    bar(line.left(), at, "accent");
    let held = response.hovered() || response.dragged();
    ui.painter().rect_filled(Rect::from_center_size(pos2(at, rect.center().y), Vec2::new(grip, height - 2.0 * qnc_style::size("space.tight"))), control_corner(), colour(if held { "text" } else { "accent" }));
    response
}
