//! A block of QNC-AI's Settings form: the tray of this computer (user 2026-11-23: "u postavkama
//! trebaju biti checkboxovi za postavljanje onoga što će se vidjeti u trayu"; "to možemo imati kao
//! postavku u Postavkama, na taj način ništa nije hardkodirano").
//!
//! - the way the tray works (its mode) and whether it starts with the system, written at once;
//! - a box for every item the tray's menu may show (`qnc-tray-menu`), written at once; Quit is
//!   always there;
//! - the form each mode opens after the ingest Wizard (`qnc-tray-mode`):
//!   one of the application catalog's forms (`data/application-catalog.json`) or none;
//!   written on Save.
//!
//! What the tray shows changes at its next look (it reads the setting again).

use std::collections::BTreeSet;
use std::path::Path;

use eframe::egui;
use qnc_settings_block::Pen;
use qnc_tray_mode::{Forms, Opens};
use qnc_wizard_text::text;

/// The tray's name among the programs the system starts.
const NAME: &str = "QNC AI tray";

/// The program of the tray, beside this one.
fn tray() -> Result<std::path::PathBuf, String> {
    let beside = std::env::current_exe().map_err(|error| error.to_string())?;
    Ok(beside.with_file_name(format!("qnc-ai-tray{}", std::env::consts::EXE_SUFFIX)))
}

#[derive(Clone, Default)]
struct Draft {
    mode: Option<qnc_tray_mode::Mode>,
    starts: bool,
    works_said: Option<Result<String, String>>,
    hidden: BTreeSet<String>,
    forms: Forms,
    /// The catalog's forms: (program, label).
    apps: Vec<(String, String)>,
    menu_said: Option<Result<String, String>>,
    forms_said: Option<Result<String, String>>,
}

impl Draft {
    fn read(root: &Path) -> Self {
        let mut draft = Self::default();
        match qnc_tray_mode::read(root) {
            Ok(mode) => draft.mode = mode,
            Err(error) => draft.works_said = Some(Err(error)),
        }
        match tray().and_then(|tray| qnc_autostart::on(NAME, &tray)) {
            Ok(starts) => draft.starts = starts,
            Err(error) => draft.works_said = Some(Err(error)),
        }
        match qnc_tray_menu::hidden(root) {
            Ok(hidden) => draft.hidden = hidden,
            Err(error) => draft.menu_said = Some(Err(error)),
        }
        match qnc_tray_mode::forms(root) {
            Ok(forms) => draft.forms = forms,
            Err(error) => draft.forms_said = Some(Err(error)),
        }
        match apps(root) {
            Ok(apps) => draft.apps = apps,
            Err(error) => draft.forms_said = Some(Err(error)),
        }
        draft
    }
}

/// The forms of the application catalog of this QNC: their program and their name.
fn apps(root: &Path) -> Result<Vec<(String, String)>, String> {
    let file = root.join("data").join("application-catalog.json");
    let text = std::fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
    let catalog: qnc_application_catalog::Catalog = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", file.display()))?;
    Ok(catalog.applications.into_iter().map(|app| (app.standalone_executable, app.label)).collect())
}

/// Draws the block with the settings style block's pen.
pub fn show(ui: &mut egui::Ui, root: &Path, pen: &Pen) {
    let id = egui::Id::new(("qnc-tray-settings-view", root.to_string_lossy().to_string()));
    let mut draft = ui.ctx().data_mut(|data| data.get_temp::<Draft>(id)).unwrap_or_else(|| Draft::read(root));
    works(ui, root, pen, &mut draft);
    menu(ui, root, pen, &mut draft);
    forms(ui, root, pen, &mut draft);
    ui.ctx().data_mut(|data| data.insert_temp(id, draft));
}

/// How the tray works here and whether it starts with the system; a change is written at once.
fn works(ui: &mut egui::Ui, root: &Path, pen: &Pen, draft: &mut Draft) {
    pen.title(ui, "settings_tray.works_title", "settings_tray.works_hint");
    let modes: Vec<(String, String)> = qnc_tray_mode::ALL.iter().map(|mode| (mode.key().to_string(), text(mode.label()))).collect();
    let current = draft.mode.map(|mode| mode.key()).unwrap_or_default();
    let mut chosen = None;
    pen.row(ui, &text("settings_tray.mode"), |ui, row| chosen = row.choice(ui, "qnc-tray-mode", row.width * 0.45, current, &modes), |_, _| {});
    if let Some(mode) = chosen.and_then(|key| qnc_tray_mode::ALL.into_iter().find(|mode| mode.key() == key)) {
        let written = qnc_tray_mode::write(root, mode);
        if written.is_ok() {
            draft.mode = Some(mode);
        }
        draft.works_said = Some(written.map(|()| text("machine.saved")));
    }
    if pen.check_line(ui, &mut draft.starts, &text("settings_tray.starts"), true) {
        let written = tray().and_then(|tray| qnc_autostart::set(NAME, &tray, draft.starts));
        if written.is_err() {
            draft.starts = !draft.starts;
        }
        draft.works_said = Some(written.map(|()| text("machine.saved")));
    }
    pen.said(ui, &draft.works_said);
}

/// A box for every item of the tray's menu; a change is written at once.
fn menu(ui: &mut egui::Ui, root: &Path, pen: &Pen, draft: &mut Draft) {
    pen.title(ui, "settings_tray.menu_title", "settings_tray.menu_hint");
    let mut changed = false;
    for item in qnc_tray_menu::ALL {
        let mut shown = !item.may_hide() || !draft.hidden.contains(item.code());
        if pen.check_line(ui, &mut shown, &text(item.label()), item.may_hide()) {
            if shown {
                draft.hidden.remove(item.code());
            } else {
                draft.hidden.insert(item.code().to_string());
            }
            changed = true;
        }
    }
    if changed {
        draft.menu_said = Some(qnc_tray_menu::set_hidden(root, &draft.hidden).map(|()| text("machine.saved")));
    }
    pen.said(ui, &draft.menu_said);
}

/// The form each mode opens: one of the catalog's forms or none,; Save writes them.
fn forms(ui: &mut egui::Ui, root: &Path, pen: &Pen, draft: &mut Draft) {
    pen.title(ui, "settings_tray.forms_title", "settings_tray.forms_hint");
    let choices: Vec<(String, String)> = std::iter::once((String::new(), text("settings_tray.form_none"))).chain(draft.apps.iter().cloned()).collect();
    for (index, mode) in qnc_tray_mode::ALL.into_iter().enumerate() {
        let program = draft.forms.of(mode).map(|opens| opens.program.clone()).unwrap_or_default();
        let mut chosen = None;
        pen.row(
            ui,
            &text(mode.label()),
            |ui, row| {
                chosen = row.choice(ui, ("qnc-tray-form", index), row.width * 0.45, &program, &choices);
            },
            |_, _| {},
        );
        if let Some(program) = chosen {
            draft.forms.set(mode, Some(Opens { program, args: Vec::new() }));
        }
    }
    let mut save = false;
    pen.buttons(ui, |ui, buttons| save = buttons.primary(ui, &text("machine.save"), true));
    if save {
        draft.forms_said = Some(qnc_tray_mode::set_forms(root, &draft.forms).map(|()| text("machine.saved")));
    }
    pen.said(ui, &draft.forms_said);
}
