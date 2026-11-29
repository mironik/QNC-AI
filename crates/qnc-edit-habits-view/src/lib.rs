//! QNC-AI Settings, tab User, group Editing habits (user 2026-11-29): one row per habit the
//! contract lists (`qnc-edit-habits`), each with what it does written under it. The row writes the
//! user's choice through the block that owns the habits; nothing of a habit is decided here. The
//! texts of a habit are `habit.<id>`, `habit.<id>.hint` and `habit.<id>.<choice>`. Drawn with the
//! settings style block.

use std::path::Path;

use eframe::egui;
use qnc_settings_block::Pen;
use qnc_wizard_text::{fill, text};

/// Draws the group into `ui`.
pub fn show(ui: &mut egui::Ui, root: &Path, pen: &Pen) {
    match qnc_user_settings::user_name() {
        Ok(user) => pen.heading(ui, &fill("habits.heading", &[("user", &user)])),
        Err(error) => {
            pen.said(ui, &Some(Err(fill("user.no_user", &[("error", &error)]))));
            return;
        }
    }
    pen.hint(ui, &text("habits.hint"));
    // What a row last said stays until another row says something.
    let said_id = egui::Id::new(("qnc-edit-habits-said", root.to_string_lossy().to_string()));
    let mut said = ui.ctx().data_mut(|data| data.get_temp::<Option<Result<String, String>>>(said_id)).flatten();
    let chosen = qnc_edit_habits::chosen(root);
    for habit in qnc_edit_habits::habits() {
        let current = chosen.get(&habit.id).cloned().unwrap_or_else(|| habit.default.clone());
        let choices: Vec<(String, String)> = habit.choices.iter().map(|choice| (choice.clone(), text(&format!("habit.{}.{choice}", habit.id)))).collect();
        if let Some(value) = pen.choice(ui, &text(&format!("habit.{}", habit.id)), &format!("qnc_habit_{}", habit.id), &current, &choices) {
            said = Some(match qnc_edit_habits::choose(root, &habit.id, &value) {
                Ok(()) => Ok(text("habits.after_restart")),
                Err(error) => Err(error),
            });
        }
        pen.hint(ui, &text(&format!("habit.{}.hint", habit.id)));
    }
    pen.said(ui, &said);
    ui.ctx().data_mut(|data| data.insert_temp(said_id, said));
}
