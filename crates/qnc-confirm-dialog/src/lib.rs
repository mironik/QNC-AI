//! A modal yes/no question over the whole window (from the Project delete dialogs:
//! backdrop, 418x162 box, title, subject, NE / DA). Passive: it draws and answers; the
//! caller decides what the answer does. It knows no application.

use eframe::egui::{self, Sense, Vec2};

/// The texts of one question.
#[derive(Debug, Clone, Copy)]
pub struct Question<'a> {
    /// Unique among the dialogs of the window.
    pub id: &'a str,
    pub title: &'a str,
    pub subject: &'a str,
    pub no: &'a str,
    pub yes: &'a str,
}

/// Shows the question; `Some(true)` for yes, `Some(false)` for no, `None` while open.
pub fn show(ctx: &egui::Context, question: Question<'_>) -> Option<bool> {
    let screen_rect = ctx.screen_rect();
    egui::Area::new(egui::Id::new((question.id, "backdrop")))
        .order(egui::Order::Foreground)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen_rect.size(), Sense::click());
            ui.painter().rect_filled(rect, 0.0, qnc_ui_kit::dialog_shade());
        });

    let dialog = egui::Area::new(egui::Id::new((question.id, "confirm")))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            qnc_ui_kit::dialog_frame()
                .show(ui, |ui| {
                    ui.set_width(qnc_style::size("dialog.confirm_width"));
                    qnc_ui_kit::dialog_title(ui, question.title);
                    ui.label(qnc_ui_kit::muted(question.subject));
                    ui.add_space(qnc_style::size("space.wider"));
                    qnc_ui_kit::answer_row(ui, |ui| {
                        let yes = qnc_ui_kit::main_button(ui, question.yes, true).clicked();
                        let no = qnc_ui_kit::button(ui, question.no, true, false).clicked();
                        if no { Some(false) } else { yes.then_some(true) }
                    })
                })
                .inner
        });
    // A press beside the dialog brings the shade up: never over the dialog.
    ctx.move_to_top(dialog.response.layer_id);
    dialog.inner
}
