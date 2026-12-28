//! The window of a project's history over the form (user 2026-11-25: Ctrl+Shift+H): the moments
//! newest first (when, who, which piece, what), who owns the project, a row lit, and going back
//! to the moment of the lit row. Passive paint only: what it shows comes from
//! `qnc-project-history`, a click gives back the catalog action and its row.

use eframe::egui::{self, Align2, ScrollArea, Vec2};
use qnc_project_history::{HistoryView, OPEN, RESTORE};

/// The action that lights a row (a click; its value is the row).
pub const LIGHT: &str = "project_history_light";

fn style_width() -> f32 {
    qnc_style::size("history.width")
}
fn style_list_height() -> f32 {
    qnc_style::size("history.list_height")
}

/// Shows the window in the middle of the screen over everything; the action clicked and its row.
pub fn show(ctx: &egui::Context, view: &HistoryView) -> Option<(&'static str, Option<i64>)> {
    let mut asked = None;
    egui::Area::new(egui::Id::new("qnc_project_history"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            qnc_ui_kit::dialog_frame().show(ui, |ui| {
                ui.set_width(style_width());
                qnc_ui_kit::dialog_title(ui, qnc_ui_text::text("history.title"));
                ui.label(qnc_ui_kit::muted(&view.owner));
                ui.add_space(qnc_style::size("space.normal"));
                let lit_id = egui::Id::new("qnc_project_history_lit");
                let shown_lit = ui.ctx().memory(|memory| memory.data.get_temp::<usize>(lit_id));
                ScrollArea::vertical().max_height(style_list_height()).auto_shrink([false, true]).show(ui, |ui| {
                    for (at, row) in view.rows.iter().enumerate() {
                        let lit = at == view.lit;
                        let response = qnc_ui_kit::list_row(ui, lit, qnc_ui_kit::plain(row));
                        if lit && shown_lit != Some(at) {
                            response.scroll_to_me(None);
                        }
                        if response.double_clicked() {
                            asked = Some((RESTORE, Some(at as i64)));
                        } else if response.clicked() {
                            asked = Some((LIGHT, Some(at as i64)));
                        }
                    }
                });
                ui.ctx().memory_mut(|memory| memory.data.insert_temp(lit_id, view.lit));
                if !view.message.is_empty() {
                    ui.add_space(qnc_style::size("space.normal"));
                    ui.label(qnc_ui_kit::plain(&view.message));
                }
                ui.add_space(qnc_style::size("space.wide"));
                qnc_ui_kit::answer_row(ui, |ui| {
                    if qnc_ui_kit::main_button(ui, qnc_ui_text::text("history.go_back"), view.may && !view.working).clicked() {
                        asked = Some((RESTORE, Some(view.lit as i64)));
                    }
                    if qnc_ui_kit::button(ui, qnc_ui_text::text("history.close"), true, false).clicked() {
                        asked = Some((OPEN, None));
                    }
                });
            });
        });
    asked
}
