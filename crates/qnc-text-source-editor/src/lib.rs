//! TextSourceEditor (user 2026-10-28): the small editor at the bottom of a panel where text is
//! written and corrected before it goes somewhere (the OFF text of the script goes into its
//! table with Add OFF). It paints the text it is given, in the line above it what the text is
//! (its words and its length to read; user 2026-11-30: above the text, the text takes the rest)
//! and the buttons the caller names; it gives back the text when typing
//! changed it, or the action of a pressed button. It holds no text, reads nothing and knows no
//! form: the caller keeps the text and gives it again at the next paint.

use eframe::egui::{self, RichText};

pub const MODULE_ID: &str = "qnc.module.text-source-editor";

/// A button under the text: its label, the catalog action it stands for, what it names (empty:
/// nothing; for example the kind of block the text goes in as) and whether it can be
/// pressed now.
pub struct EditorButton<'a> {
    pub label: &'a str,
    pub action_id: &'a str,
    pub target: &'a str,
    pub enabled: bool,
    /// The group the button belongs to; buttons of one group stand together and a wider gap
    /// parts the groups (user 2026-11-01: buttons in logical groups, not scattered).
    pub group: u8,
}

/// The gap between two groups of buttons.
fn style_group_gap() -> f32 {
    qnc_style::size("text_editor.group_gap")
}

/// What the editor shows.
pub struct Editor<'a> {
    /// The id the editor keeps its cursor under (one per place it is shown).
    pub id: &'a str,
    pub title: &'a str,
    pub text: &'a str,
    /// What the text is (for example its words and how long it takes to read), beside the title
    /// above the text.
    pub info: &'a str,
    /// Shown greyed in an empty editor.
    pub hint: &'a str,
    pub buttons: &'a [EditorButton<'a>],
    /// A second field beside the text, hidden until its button opens it (the shots the reporter
    /// wants for an OFF); `None`: the text alone.
    pub second: Option<Second<'a>>,
}

fn focus_id(id: &str) -> egui::Id {
    egui::Id::new(("qnc_text_source_editor_focus", id))
}

/// The editor `id` takes the keyboard the next time it is shown, so the cursor is in it at once
/// (user 2026-11-03: a click on NAJAVA opens the box, the cursor has to be in it). Once only;
/// a click elsewhere afterwards keeps its focus.
pub fn focus(ctx: &egui::Context, id: &str) {
    ctx.data_mut(|data| data.insert_temp(focus_id(id), true));
}

/// The second field: a button on the right of the title row opens and hides it (user
/// 2026-11-30: while the text is written it is not seen, and its button stands on the right so
/// no height is lost). Open, it stands right of the text, its name above it; the editor keeps
/// its height. Whether it is open is the caller's to keep.
pub struct Second<'a> {
    /// The label of the button that opens and hides it.
    pub button: &'a str,
    pub label: &'a str,
    pub text: &'a str,
    pub hint: &'a str,
    pub open: bool,
}

/// The share of the editor's width the second field takes when open.
fn style_second_share() -> f32 {
    qnc_style::size("text_editor.second_share")
}

/// What the editor gave back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Typing changed the text; the whole new text.
    Text(String),
    /// Typing changed the second field; its whole new text.
    Second(String),
    /// The button of the second field was pressed: it opens (`true`) or hides.
    SecondOpen(bool),
    /// A button was pressed; its action and what it names.
    Button(String, Option<String>),
}

/// Paints the editor over the whole of `ui` (the text takes what the title, info and buttons
/// leave).
pub fn show(ui: &mut egui::Ui, editor: &Editor<'_>, theme: &qnc_desktop_theme::Theme) -> Option<Answer> {
    let mut answer = None;
    let style = qnc_ui_kit::ChromeButtonStyle { text: theme.text, border: theme.border, focus: theme.focus, height: theme.chrome_control_height };
    ui.horizontal(|ui| {
        ui.label(RichText::new(editor.title).color(theme.text_muted).size(theme.font_ui));
        if !editor.info.is_empty() {
            ui.add_space(style_group_gap());
            ui.label(RichText::new(editor.info).color(theme.text_muted).size(theme.font_ui));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(second) = &editor.second {
                // Hidden with something written, the button says so.
                let label = if second.open || second.text.trim().is_empty() { second.button.to_string() } else { format!("{} •", second.button) };
                if qnc_ui_kit::chrome_button(ui, &label, true, second.open, style).clicked() {
                    answer = Some(Answer::SecondOpen(!second.open));
                }
                ui.add_space(style_group_gap());
            }
            let mut group = None;
            for button in editor.buttons.iter().rev() {
                if group.is_some_and(|group| group != button.group) {
                    ui.add_space(style_group_gap());
                }
                group = Some(button.group);
                if qnc_ui_kit::chrome_button(ui, button.label, button.enabled, false, style).clicked() {
                    answer = Some(Answer::Button(button.action_id.to_string(), (!button.target.is_empty()).then(|| button.target.to_string())));
                }
            }
        });
    });
    let height = ui.available_height().max(48.0);
    let open = editor.second.as_ref().filter(|second| second.open);
    let gap = ui.spacing().item_spacing.x;
    let second_width = if open.is_some() { (ui.available_width() * style_second_share()).floor() } else { 0.0 };
    let text_width = ui.available_width() - if open.is_some() { second_width + gap } else { 0.0 };
    let mut text = editor.text.to_string();
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(text_width, height), egui::Layout::top_down(egui::Align::Min), |ui| {
            egui::ScrollArea::vertical().id_salt((editor.id, "scroll")).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
                let edit = qnc_ui_kit::text_area(&mut text)
                    .id_salt(editor.id)
                    .hint_text(editor.hint)
                    .font(egui::FontId::proportional(theme.font_ui + 1.0))
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .frame(true);
                let response = ui.add_sized([ui.available_width(), height.max(ui.available_height())], edit);
                if ui.ctx().data_mut(|data| data.remove_temp::<bool>(focus_id(editor.id))).is_some() {
                    response.request_focus();
                }
                if response.changed() && answer.is_none() {
                    answer = Some(Answer::Text(text.clone()));
                }
            });
        });
        let Some(second) = open else { return };
        ui.allocate_ui_with_layout(egui::vec2(second_width, height), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.label(RichText::new(second.label).color(theme.text_muted).size(theme.font_ui));
            let mut text = second.text.to_string();
            let edit = qnc_ui_kit::text_area(&mut text)
                .id_salt((editor.id, "second"))
                .hint_text(second.hint)
                .font(egui::FontId::proportional(theme.font_ui))
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .frame(true);
            let rest = ui.available_height().max(36.0);
            if ui.add_sized([ui.available_width(), rest], edit).changed() && answer.is_none() {
                answer = Some(Answer::Second(text));
            }
        });
    });
    answer
}
