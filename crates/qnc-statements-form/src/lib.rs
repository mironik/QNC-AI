//! The form Statements (user 2026-12-27: "od tih resursa slozi ui za izjave koja se otvara unutar
//! desktopa"): what stands where is in `contracts/forms/statements.form.json`, the resources draw it.
//! Here are only the values it shows and what its codes do to them. The values are test ones: no
//! project is read and nothing is written until the functions are joined to it.

use eframe::egui;
use qnc_board_form::BoardForm;
use qnc_shell_desktop_api::ShellDesktopApp;
use qnc_ui_board::{Board, Said, Values};

mod desk;
mod shown;

pub const MODULE_ID: &str = "qnc.module.statements-form";

const FORM: &str = include_str!("../../../contracts/forms/statements.form.json");
const CAPTION: &str = include_str!("../../../contracts/boards/statement-caption.board.json");
const EXISTS: &str = include_str!("../../../contracts/boards/statement-exists.board.json");
const ZOOM: &str = include_str!("../../../contracts/boards/statement-zoom.board.json");
const JOIN: &str = include_str!("../../../contracts/boards/statement-join.board.json");

pub struct StatementsForm {
    form: BoardForm,
    caption: Board,
    join: Board,
    exists: Board,
    zoom: Board,
    desk: desk::Desk,
    pictures: Option<qnc_resources_form::samples::Pictures>,
    values: Values,
}

impl Default for StatementsForm {
    fn default() -> Self {
        Self { form: BoardForm::read(FORM), caption: Board::read(CAPTION), join: Board::read(JOIN), exists: Board::read(EXISTS), zoom: Board::read(ZOOM), desk: Default::default(), pictures: None, values: Values::default() }
    }
}

impl ShellDesktopApp for StatementsForm {
    fn show_desktop(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.pictures.is_none() {
            self.pictures = Some(qnc_resources_form::samples::Pictures::new(ctx));
            self.refresh();
        }
        let mut said = self.form.show(ui, &mut self.values);
        if let Some(ask) = match self.desk.asks {
            Some(desk::Ask::Join) => Some(&self.join),
            Some(desk::Ask::Exists) => Some(&self.exists),
            Some(desk::Ask::Zoom) => Some(&self.zoom),
            Some(desk::Ask::New | desk::Ask::Caption) => Some(&self.caption),
            None => None,
        } {
            // What lies under a question is not pressed.
            said = ask.show_window(ctx, 0.0, &mut self.values);
        }
        if let Some(Said { code, entry }) = said {
            if let Some(text) = self.desk.act(&code, entry.as_deref(), &mut self.values) {
                ctx.copy_text(text);
            }
            self.refresh();
            ctx.request_repaint();
        }
    }
}

impl StatementsForm {
    fn refresh(&mut self) {
        if let Some(pictures) = &self.pictures {
            shown::put(&self.desk, pictures, &mut self.values);
        }
    }
}

#[cfg(test)]
mod tests;
