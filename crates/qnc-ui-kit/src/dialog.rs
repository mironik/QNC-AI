//! Every window that asks something (user 2026-12-26: "stil mora biti definiran jednom za kompletnu
//! aplikaciju, ne dodajes ga manualno po formi ili dialog boxu"): its frame, its title, the shade under
//! it and its row of buttons. A dialog calls these and has no margins, corners or order of its own.

use eframe::egui::{Align, Color32, Frame, Layout, Ui, Vec2};

use crate::common::{colour, strong, window_corner};

/// The box of a dialog.
pub fn dialog_frame() -> Frame {
    Frame::NONE
        .fill(colour("surface"))
        .stroke(strong("focus"))
        .corner_radius(window_corner())
        .inner_margin(qnc_style::size("dialog.margin"))
}

/// The title of a dialog and the space under it.
pub fn dialog_title(ui: &mut Ui, title: impl Into<String>) {
    ui.label(crate::title(title));
    ui.add_space(qnc_style::size("space.normal"));
}

/// What lies over the window under a dialog.
pub fn dialog_shade() -> Color32 {
    Color32::from_black_alpha(qnc_style::size("dialog.shade") as u8)
}

/// The buttons that answer: on the right of their row, the first one added rightmost, so the main one is
/// added first (user 2026-12-26: "dugmadi imaju desno poravnanje, ne lijevo"). More than fit wrap.
pub fn answer_row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let row = Vec2::new(ui.available_width(), qnc_style::size("controls.chrome_control_height"));
    ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center).with_main_wrap(true), |ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(qnc_style::size("buttons.standard_action_button_gap"));
        crate::even_buttons(ui, crate::style_standard_action_button_width());
        add(ui)
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    #[test]
    fn the_first_answer_is_rightmost_and_ends_with_the_dialog() {
        let mut seen = Vec::new();
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                seen = answer_row(ui, |ui| vec![ui.button("main").rect.right(), ui.button("other").rect.right(), ui.max_rect().right()]);
            });
        });
        assert!(seen[0] > seen[1]);
        assert!((seen[0] - seen[2]).abs() < 1.0, "{seen:?}");
    }
}
