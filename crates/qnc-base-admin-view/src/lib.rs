//! The administrator's view of the Ingest bases (user 2026-11-16: the administration of the bases
//! is an administrator's form): a table of every base (its name, the story that took it, its clips
//! imported, whether Ingest works in it) and Delete, asked before, for a base this user may delete.
//! The list is read on its own thread (`qnc-base-admin`); the delete runs off the form's thread.

use std::path::{Path, PathBuf};

use eframe::egui;
use qnc_base_admin::{Delete, IngestBase, Reader, Refusal, Row};
use qnc_wizard_text::{fill, text};

pub struct AdminView {
    root: PathBuf,
    reader: Reader,
    /// The base asked about ("delete it?").
    asking: Option<IngestBase>,
    deleting: Option<Delete>,
    /// What the last delete said, and whether it went well.
    said: Option<(String, bool)>,
}

impl AdminView {
    pub fn new(root: &Path) -> Self {
        Self { root: root.to_path_buf(), reader: Reader::start(root), asking: None, deleting: None, said: None }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.reader.poll();
        if let Some(result) = self.deleting.as_ref().and_then(Delete::poll) {
            let label = self.deleting.take().map(|delete| delete.label).unwrap_or_default();
            self.said = Some(match result {
                Ok(()) => (fill("tray.base_deleted", &[("base", &label)]), true),
                Err(error) => (fill("tray.base_delete_failed", &[("base", &label), ("error", &error)]), false),
            });
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        // The settings are the administrator's (user 2026-11-16: "admin upravlja postavkama").
        egui::TopBottomPanel::bottom("qnc-base-admin-answers").frame(egui::Frame::NONE).show_separator_line(false).show_inside(ui, |ui| {
            qnc_ui_kit::answer_row(ui, |ui| {
                if qnc_ui_kit::button(ui, &text("admin.settings"), true, false).clicked() {
                    if let Err(error) = qnc_ai_open::open(&self.root, "qnc-ai-settings") {
                        self.said = Some((error, false));
                    }
                }
            });
        });
        // What the view says stands on one line that is always there, so nothing under it moves.
        ui.label(match (&self.deleting, &self.said) {
            (Some(delete), _) => qnc_ui_kit::muted(fill("tray.base_deleting", &[("base", &delete.label)])),
            (None, Some((line, true))) => qnc_ui_kit::muted(line),
            (None, Some((line, false))) => qnc_ui_kit::error(line),
            (None, None) => qnc_ui_kit::muted(" "),
        });
        self.bases(ui);
        self.question(ui.ctx());
    }

    /// The table: the clips imported, the base and Delete at the right, each in the columns of a field row.
    fn bases(&mut self, ui: &mut egui::Ui) {
        let rows = match self.reader.last() {
            None => Err(qnc_ui_kit::muted(text("admin.reading"))),
            Some(Err(error)) => Err(qnc_ui_kit::error(error)),
            Some(Ok(rows)) if rows.is_empty() => Err(qnc_ui_kit::muted(text("admin.no_bases"))),
            Some(Ok(rows)) => Ok(rows.clone()),
        };
        let rows = match rows {
            Ok(rows) => rows,
            Err(line) => {
                ui.label(line);
                return;
            }
        };
        self.rows(ui, rows);
    }

    fn rows(&mut self, ui: &mut egui::Ui, rows: Vec<Row>) {
        let busy = self.deleting.is_some() || self.asking.is_some();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = ui.available_width();
            qnc_ui_kit::field_row_with_buttons(ui, width, &text("admin.clips"), |ui, _| ui.label(qnc_ui_kit::heading(text("admin.base"))), |_| {});
            qnc_ui_kit::rule(ui);
            for row in rows {
                let clips = row.progress.as_ref().map_or_else(|| "?".into(), |progress| format!("{} / {}", progress.imported, progress.clips));
                let name = |ui: &mut egui::Ui, _: f32| {
                    ui.label(qnc_ui_kit::plain(row.base.shown()));
                    if row.base.active {
                        ui.label(qnc_ui_kit::muted(text("admin.active")));
                    }
                };
                let delete = |ui: &mut egui::Ui| {
                    let delete = qnc_ui_kit::danger_button(ui, &text("admin.delete"), !busy && row.may_delete.is_ok(), false);
                    let delete = match &row.may_delete {
                        Err(refusal) => delete.on_disabled_hover_text(why(refusal, &row.base)),
                        Ok(()) => delete,
                    };
                    if delete.clicked() {
                        (self.asking, self.said) = (Some(row.base.clone()), None);
                    }
                };
                qnc_ui_kit::field_row_with_buttons(ui, width, &clips, name, delete);
                qnc_ui_kit::rule(ui);
            }
        });
    }

    /// "Delete it?" in the dialog every window asks with.
    fn question(&mut self, ctx: &egui::Context) {
        let Some(base) = self.asking.clone() else { return };
        let asked = fill("tray.delete_base_ask", &[("base", &base.shown())]);
        let (title, subject) = asked.split_once("\n\n").unwrap_or((&asked, ""));
        let question = qnc_confirm_dialog::Question { id: "qnc-base-admin-delete", title, subject, no: &text("admin.cancel"), yes: &text("admin.yes") };
        if let Some(yes) = qnc_confirm_dialog::show(ctx, question) {
            self.asking = None;
            if yes {
                self.deleting = Some(Delete::start(&self.root, &base));
            }
        }
    }
}

/// Why this user may not delete the base.
fn why(refusal: &Refusal, base: &IngestBase) -> String {
    match refusal {
        Refusal::NotOwner { user, computer } => fill("tray.delete_base_not_owner", &[("base", base.label()), ("user", user), ("computer", computer)]),
        Refusal::NoOwner => fill("tray.delete_base_no_owner", &[("base", base.label())]),
        Refusal::Unread(error) => fill("tray.base_delete_failed", &[("base", base.label()), ("error", error)]),
        Refusal::UsedBy { projects } => fill("tray.delete_base_used", &[("base", base.label()), ("projects", projects)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One picture of the table and the question, with these events of the mouse.
    fn frame(ctx: &egui::Context, view: &mut AdminView, rows: &[Row], events: Vec<egui::Event>) {
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0)));
        let _ = ctx.run(egui::RawInput { screen_rect, events, ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| view.rows(ui, rows.to_vec()));
            view.question(ctx);
        });
    }

    fn click(ctx: &egui::Context, view: &mut AdminView, rows: &[Row], pos: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![egui::Event::PointerMoved(pos)], vec![button(true)], vec![button(false)], vec![]] {
            frame(ctx, view, rows, events);
        }
    }

    #[test]
    fn delete_at_the_right_asks_first_and_cancel_deletes_nothing() {
        let base = |id: &str| IngestBase { id: id.into(), name: format!("Ingest {id}"), uri: String::new(), project_name: None, active: false, title: String::new(), location: String::new(), description: String::new(), analysis: String::new(), operator: String::new() };
        let rows = [Row { base: base("a"), progress: None, may_delete: Ok(()) }, Row { base: base("b"), progress: None, may_delete: Err(Refusal::NoOwner) }];
        let mut view = AdminView::new(&std::env::temp_dir().join("qnc-base-admin-view-none"));
        let ctx = egui::Context::default();
        // Down the right edge: the first base is asked about, the one this user may not delete never.
        let mut asked = Vec::new();
        for y in (10..200).step_by(6) {
            click(&ctx, &mut view, &rows, egui::pos2(970.0, y as f32));
            asked.extend(view.asking.take().map(|base| base.id));
        }
        assert!(!asked.is_empty() && asked.iter().all(|id| id == "a"), "{asked:?}");
        // The question is answered in the shared dialog, in the middle of the window.
        view.asking = Some(rows[0].base.clone());
        for y in (250..400).step_by(6) {
            click(&ctx, &mut view, &rows, egui::pos2(500.0 + 40.0, y as f32));
        }
        assert!(view.asking.is_none() && view.deleting.is_none(), "cancelled");
    }
}
