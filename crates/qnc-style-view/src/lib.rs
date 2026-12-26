//! QNC-AI Settings, tab User, the group of the style (user 2026-12-26: "u tim korisnickim postavkama
//! treba postojati i opcija vracanja na originalne postavke ili ucitavanje nekog od spremljenih
//! stilova"). It only draws and asks: the styles and the panels' places are `qnc-style`'s.

use std::{path::Path, time::{Duration, Instant}};

use eframe::egui;
use qnc_settings_block::Pen;
use qnc_wizard_text::{fill, text};

/// How often the user's styles are read again.
const READ_EVERY: Duration = Duration::from_secs(1);
/// The choice that is the original.
const ORIGINAL: &str = "";

#[derive(Clone, Default)]
struct State {
    read: Option<Instant>,
    own: Vec<(String, String)>,
    name: String,
    deleting: bool,
    said: Option<Result<String, String>>,
}

/// Draws the group into `ui`.
pub fn show(ui: &mut egui::Ui, root: &Path, pen: &Pen) {
    let id = egui::Id::new(("qnc-style-view", root.to_string_lossy().to_string()));
    let mut state = ui.ctx().data_mut(|data| data.get_temp::<State>(id)).unwrap_or_default();
    if state.read.is_none_or(|read| read.elapsed() >= READ_EVERY) {
        let (own, errors) = qnc_style::own_styles(root);
        (state.own, state.read) = (own, Some(Instant::now()));
        if let Some(error) = errors.into_iter().next() {
            state.said = Some(Err(error));
        }
    }
    pen.title(ui, "style_view.title", "style_view.hint");
    let own = qnc_style::chosen();
    let mut choices = vec![(ORIGINAL.to_string(), fill("style_view.locked", &[("name", "QNC")]))];
    choices.extend(state.own.iter().cloned());
    let current = own.as_ref().map_or(ORIGINAL, |(id, _)| id);
    if let Some(chosen) = pen.choice(ui, &text("style_view.style"), "qnc_style", current, &choices) {
        did(&mut state, qnc_style::choose(root, Some(chosen.as_str()).filter(|id| *id != ORIGINAL)));
    }
    let changes = qnc_style::changes().len();
    let told = if changes > 0 { fill("style_view.changes", &[("count", &changes.to_string())]) } else { text("style_view.no_changes") };
    if let Some((id, _)) = &own {
        let (mut save, mut delete) = (false, false);
        pen.row(ui, &text("style_view.own"), |ui, row| {
            row.words(ui, &told);
        }, |ui, buttons| save = buttons.primary(ui, &text("style_view.save"), changes > 0));
        pen.row(ui, "", |_, _| {}, |ui, buttons| delete = buttons.action(ui, &text(if state.deleting { "style_view.delete_sure" } else { "style_view.delete" })));
        if save {
            did(&mut state, qnc_style::save(root));
        }
        if delete && state.deleting {
            did(&mut state, qnc_style::delete(root, id));
        } else if delete {
            state.deleting = true;
        }
    } else if changes > 0 {
        pen.hint(ui, &told);
    }
    let (mut make, named) = (false, !state.name.trim().is_empty());
    pen.row(ui, &text("style_view.new"), |ui, row| {
        row.input(ui, &mut state.name, row.width, &text("style_view.new_hint"));
    }, |ui, buttons| make = buttons.primary(ui, &text("style_view.make"), named));
    if make {
        let made = qnc_style::save_new(root, &state.name);
        if made.is_ok() {
            state.name.clear();
        }
        did(&mut state, made);
    }
    let (mut edit, mut panels, mut original) = (false, false, false);
    pen.row(ui, &text("style_view.edit"), |ui, row| row.words(ui, &text("style_view.edit_hint")), |ui, buttons| edit = buttons.action(ui, &text("style_view.edit_open")));
    let placed = qnc_style::panels_placed();
    let words = text(if placed { "style_view.panels_moved" } else { "style_view.panels_still" });
    pen.row(ui, &text("style_view.panels"), |ui, row| row.words(ui, &words), |ui, buttons| panels = buttons.primary(ui, &text("style_view.panels_back"), placed));
    pen.row(ui, &text("style_view.original"), |ui, row| row.words(ui, &text("style_view.original_hint")), |ui, buttons| {
        original = buttons.primary(ui, &text("style_view.back"), own.is_some() || placed || changes > 0);
    });
    if edit {
        qnc_form_look::ask_editor(ui.ctx());
    }
    if panels {
        did(&mut state, qnc_style::panels_back(root));
    }
    if original {
        did(&mut state, qnc_style::choose(root, None));
    }
    pen.said(ui, &state.said);
    ui.ctx().data_mut(|data| data.insert_temp(id, state));
}

fn did(state: &mut State, done: Result<(), String>) {
    (state.said, state.deleting, state.read) = (Some(done.map(|()| text("style_view.done"))), false, None);
}
