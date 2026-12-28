//! The small window where the style is edited, the same in every window of QNC-AI: every colour and
//! size by group, those of the window it was opened from first, with a search. A change is drawn at
//! once; Save writes it into the user's own style (the original is locked: a new style is named first),
//! Back returns to what is saved.

use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};

use eframe::egui::{self, RichText};
use qnc_style::Said;
use qnc_wizard_text::text;

/// Whether the editor of this program is open.
static EDITING: AtomicBool = AtomicBool::new(false);
/// The part taken in the form, by its name in the style.
static TAKEN: Mutex<Option<String>> = Mutex::new(None);
/// The groups of the style this program's window draws with.
static HERE: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn editing() -> bool {
    EDITING.load(Ordering::Relaxed)
}

pub(crate) fn taken() -> Option<String> {
    TAKEN.lock().ok().and_then(|taken| taken.clone())
}

pub(crate) fn take(name: Option<String>) {
    if let Ok(mut taken) = TAKEN.lock() {
        *taken = name;
    }
}

/// The groups the window of this program draws with: the editor shows them first.
pub fn about(groups: &[&str]) {
    if let Ok(mut here) = HERE.lock() {
        groups.iter().filter(|group| !here.iter().any(|had| had == *group)).map(|group| group.to_string()).collect::<Vec<_>>().into_iter().for_each(|group| here.push(group));
    }
}

/// Opens the editor of this program, or shuts it when open (the hidden button before the title).
pub fn ask_editor(ctx: &egui::Context) {
    shut_or_open(!editing());
    ctx.request_repaint();
}

fn shut_or_open(open: bool) {
    EDITING.store(open, Ordering::Relaxed);
    if !open {
        take(None);
    }
}

/// The setting of this computer that opens the editor with every window (`data/form-look-editor.json`).
pub(crate) fn open_as_set(root: &Path) {
    let path = root.join("data").join("form-look-editor.json");
    let Ok(setting) = std::fs::read_to_string(&path) else { return };
    match serde_json::from_str::<serde_json::Value>(&setting) {
        Ok(setting) if setting["open"] == true => shut_or_open(true),
        Ok(_) => {}
        Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("style editor setting {} unreadable: {error}", path.display())),
    }
}

/// The step of a size: a share by hundredths of what a point is.
pub(crate) fn step(name: &str) -> f32 {
    match qnc_style::built_size(name) {
        Some(built) if built.fract() != 0.0 && built < 1.0 => 0.005,
        Some(built) if built.fract() != 0.0 || name.starts_with("line.") || name.ends_with("border_width") || name.ends_with("_frame") => 0.5,
        _ => 1.0,
    }
}

/// Changes a size by `by`, never out of its room; `whole` puts it on its step.
pub(crate) fn change(name: &str, by: f32, whole: bool) {
    let Some(built) = qnc_style::built_size(name) else { return };
    let (room, step) = (qnc_style::room(name, built), step(name));
    let mut size = qnc_style::size(name) + by;
    if whole {
        size = (size / step).round() * step;
    }
    qnc_style::set(name, Said::Size(size.clamp(*room.start(), *room.end())));
}

/// What a name of the style is called: its own words, else those of its last part.
pub(crate) fn label(name: &str) -> String {
    let last = name.rsplit('.').find(|part| part.parse::<usize>().is_err()).unwrap_or(name);
    let called = qnc_wizard_text::said(&format!("style.{name}")).or_else(|| qnc_wizard_text::said(&format!("style.{last}"))).unwrap_or_else(|| last.replace('_', " "));
    // One of several alike (the colours of the lengths): its place.
    match name.split('.').find_map(|part| part.parse::<usize>().ok()) {
        Some(at) => format!("{called} {}", at + 1),
        None => called,
    }
}

fn group_label(group: &str) -> String {
    qnc_wizard_text::said(&format!("style.group.{group}")).unwrap_or_else(|| group.replace('_', " "))
}

/// The parts of a name between its group and its last word (`right_settings_panel`), as said.
fn within(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split('.').filter(|part| part.parse::<usize>().is_err()).collect();
    let inner = parts.get(1..parts.len().saturating_sub(1))?;
    (!inner.is_empty()).then(|| inner.iter().map(|part| group_label(part)).collect::<Vec<_>>().join(", "))
}

/// The window of the style; a title bar holds it.
#[derive(Default)]
pub struct StyleEditor {
    find: String,
    /// The name of the style Save makes while the original is in use.
    name: String,
    note: Option<Result<String, String>>,
}

impl StyleEditor {
    /// Draws the editor while it is open. Call once per frame.
    pub fn show(&mut self, ctx: &egui::Context, root: &Path) {
        if !editing() {
            return;
        }
        let builder = egui::ViewportBuilder::default().with_title(text("style.title")).with_inner_size([440.0, 720.0]);
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("qnc-style-editor"), builder, |ctx, _| {
            if ctx.input(|input| input.viewport().close_requested()) {
                shut_or_open(false);
            }
            self.foot(ctx, root);
            egui::CentralPanel::default().show(ctx, |ui| self.list(ui));
        });
    }

    fn foot(&mut self, ctx: &egui::Context, root: &Path) {
        let (changes, own) = (qnc_style::changes().len(), qnc_style::chosen());
        egui::TopBottomPanel::bottom("qnc-style-buttons").show(ctx, |ui| {
            ui.add_space(qnc_style::size("space.small"));
            match &own {
                Some((_, name)) => drop(ui.label(qnc_wizard_text::fill("style.own", &[("name", name)]))),
                None => {
                    ui.label(text("style.original"));
                    ui.add(egui::TextEdit::singleline(&mut self.name).hint_text(text("style.new_name")).desired_width(f32::INFINITY));
                }
            }
            qnc_ui_kit::answer_row(ui, |ui| {
                let named = own.is_some() || !self.name.trim().is_empty();
                if qnc_ui_kit::main_button(ui, &text("form_look.save"), changes > 0 && named).clicked() {
                    let saved = if own.is_some() { qnc_style::save(root) } else { qnc_style::save_new(root, &self.name) };
                    self.note = Some(saved.map(|()| text("style.saved")));
                }
                if qnc_ui_kit::button(ui, &text("form_look.back"), changes > 0, false).clicked() {
                    qnc_style::back(None);
                    self.note = None;
                }
                if changes > 0 {
                    ui.label(qnc_wizard_text::fill("style.changed", &[("count", &changes.to_string())]));
                }
            });
            ui.label(text("form_look.hint"));
            match &self.note {
                Some(Ok(said)) => drop(ui.label(said)),
                Some(Err(error)) => drop(ui.colored_label(qnc_desktop_theme::danger(), error)),
                None => {}
            }
            ui.add_space(qnc_style::size("space.small"));
        });
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        ui.add(egui::TextEdit::singleline(&mut self.find).hint_text(text("style.find")).desired_width(f32::INFINITY));
        let find = self.find.trim().to_lowercase();
        let all = qnc_style::all();
        let here = HERE.lock().map(|here| here.clone()).unwrap_or_default();
        let taken = taken();
        let mut groups: Vec<&str> = all.keys().filter_map(|name| name.split('.').next()).collect();
        groups.dedup();
        groups.sort_by_cached_key(|group| (here.iter().position(|had| had == group).unwrap_or(usize::MAX), group_label(group)));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for group in groups {
                let title = group_label(group);
                let names: Vec<(&String, &Said)> = all
                    .iter()
                    .filter(|(name, _)| name.split('.').next() == Some(group))
                    .filter(|(name, _)| find.is_empty() || title.to_lowercase().contains(&find) || label(name).to_lowercase().contains(&find) || name.contains(&find))
                    .collect();
                if names.is_empty() {
                    continue;
                }
                let open = (!find.is_empty() || taken.as_deref().is_some_and(|taken| taken.split('.').next() == Some(group))).then_some(true);
                egui::CollapsingHeader::new(title).id_salt(group).default_open(here.iter().any(|had| had == group)).open(open).show(ui, |ui| rows(ui, group, &names, taken.as_deref()));
            }
        });
    }
}

fn rows(ui: &mut egui::Ui, group: &str, names: &[(&String, &Said)], taken: Option<&str>) {
    let mut part = None;
    egui::Grid::new(("qnc-style", group)).num_columns(3).spacing([12.0, 6.0]).striped(true).show(ui, |ui| {
        for (name, said) in names {
            let inner = within(name);
            if inner != part {
                if let Some(inner) = &inner {
                    ui.label(RichText::new(inner).weak());
                    ui.end_row();
                }
                part = inner;
            }
            let mut words = RichText::new(label(name));
            if taken == Some(name.as_str()) {
                words = words.color(qnc_desktop_theme::danger());
            }
            let row = ui.label(words).on_hover_text(name.as_str());
            if taken == Some(name.as_str()) && !row.is_pointer_button_down_on() {
                row.scroll_to_me(None);
            }
            control(ui, name, said);
            if qnc_style::moved(name) && qnc_ui_kit::small_button(ui, "×", true, false).on_hover_text(text("style.back")).clicked() {
                qnc_style::back(Some(name));
            }
            ui.end_row();
        }
    });
}

fn control(ui: &mut egui::Ui, name: &str, said: &Said) {
    match said {
        Said::Size(size) => {
            let Some(built) = qnc_style::built_size(name) else { return };
            let (mut size, step) = (*size, step(name));
            if ui.add(egui::DragValue::new(&mut size).range(qnc_style::room(name, built)).speed(step).max_decimals(if step < 0.1 { 3 } else { 1 })).changed() {
                qnc_style::set(name, Said::Size(size));
            }
        }
        Said::Colour(parts) => {
            let mut colour = [parts[0], parts[1], parts[2], parts.get(3).copied().unwrap_or(255)];
            let changed = if parts.len() == 4 {
                ui.color_edit_button_srgba_unmultiplied(&mut colour).changed()
            } else {
                let mut plain = [colour[0], colour[1], colour[2]];
                let changed = ui.color_edit_button_srgb(&mut plain).changed();
                colour[..3].copy_from_slice(&plain);
                changed
            };
            if changed {
                qnc_style::set(name, Said::Colour(colour[..parts.len()].to_vec()));
            }
        }
        Said::Yes(yes) => {
            let mut yes = *yes;
            if ui.checkbox(&mut yes, "").changed() {
                qnc_style::set(name, Said::Yes(yes));
            }
        }
    }
}
