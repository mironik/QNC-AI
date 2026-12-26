//! The level bar (user 2026-10-29: the meter with its NORM button is one block, placed in the
//! middle of the source timeline's bar, its size as on the Segments bar): the level meter
//! block of the player's output A1/A2 and, right of it, NORM (lit while the preview
//! normalises the loudness; a click is the N key, `toggle_loudness_normalize`).
//!
//! Passive: it measures, plays and reads nothing; the caller gives the peaks and NORM's state.

use eframe::egui::{self, PointerButton, Pos2, Rect, Ui, Vec2};

pub const MODULE_ID: &str = "qnc.module.level-bar";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The width of the meter itself (user 2026-11-13: "povećaj prikaz nivoa tona, prekratak je";
/// it was what NORM, AI and Keep left of 240 px, 78 px), of NORM, of the sound assistant's AI,
/// of its Keep and the gap before each.
fn style_meter_w() -> f32 {
    qnc_style::size("level_bar.meter_w")
}
fn style_norm_w() -> f32 {
    qnc_style::size("level_bar.norm_w")
}
fn style_ai_w() -> f32 {
    qnc_style::size("level_bar.ai_w")
}
fn style_keep_w() -> f32 {
    qnc_style::size("level_bar.keep_w")
}
fn style_gap() -> f32 {
    qnc_style::size("level_bar.gap")
}
pub fn style_height() -> f32 {
    qnc_style::size("level_bar.height")
}

/// The catalog action of a click on NORM (the N key).
pub const NORMALIZE: &str = "toggle_loudness_normalize";
/// The catalog action of a click on AI (the sound assistant on or off, user 2026-11-06).
pub const SOUND_ASSIST: &str = "toggle_sound_assist";
/// The catalog action of a click on Keep (the assistant's proposal kept as the user's curves).
pub const SOUND_ASSIST_KEEP: &str = "sound_assist_keep";

/// The least the meter gives way to, for the words of a longer language.
const LEAST_METER: f32 = 0.4;

/// How wide a button of the bar is: as the style has it, or as its word needs.
fn wide(ui: &Ui, label: &'static str, least: f32) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let word = ui.painter().layout_no_wrap(qnc_ui_text::text(label).into(), font, egui::Color32::WHITE).size().x;
    least.max(word + 2.0 * PAD + 2.0)
}

const PAD: f32 = 6.0;

/// The bar centred in `row`, or left of its middle where it would run past `until` (the header's
/// buttons), its meter shorter where it would run under `from` (the clip's name and timecodes); `normalize` is NORM's state (`None`: the form has no story to
/// normalise, NORM is shown but off), `assist` the sound assistant's (AI) the same; Keep, right
/// of AI, is there to press only while the assistant is on. The action of the button clicked.
pub fn show(ui: &mut Ui, row: Rect, (from, until): (f32, f32), levels: [Option<f32>; 2], (normalize, assist): (Option<bool>, Option<bool>), theme: &qnc_timeline::TimelineTheme) -> Option<&'static str> {
    let (norm_w, ai_w, keep_w) = (wide(ui, "story.ui.normalized", style_norm_w()), wide(ui, "story.ui.sound_assist", style_ai_w()), wide(ui, "story.ui.sound_assist_keep", style_keep_w()));
    let buttons = norm_w + ai_w + keep_w + 3.0 * style_gap();
    let right = (row.center().x + (style_meter_w() + buttons) / 2.0).min(until);
    let meter_w = (right - buttons - from).clamp(style_meter_w() * LEAST_METER, style_meter_w());
    let rect = Rect::from_center_size(Pos2::new(right - (meter_w + buttons) / 2.0, row.center().y), Vec2::new(meter_w + buttons, style_height()));
    let keep = Rect::from_min_max(Pos2::new(rect.max.x - keep_w, rect.min.y), rect.max);
    let ai = Rect::from_min_max(Pos2::new(keep.min.x - style_gap() - ai_w, rect.min.y), Pos2::new(keep.min.x - style_gap(), rect.max.y));
    let norm = Rect::from_min_max(Pos2::new(ai.min.x - style_gap() - norm_w, rect.min.y), Pos2::new(ai.min.x - style_gap(), rect.max.y));
    let meter = Rect::from_min_max(rect.min, Pos2::new(norm.min.x - style_gap(), rect.max.y));
    let style = qnc_level_meter::MeterStyle { background: theme.background, border: theme.border, text: theme.muted, zones: theme.meter };
    qnc_level_meter::show(ui, ui.make_persistent_id("qnc_level_bar_meter"), meter.shrink2(Vec2::new(0.0, 1.0)), &[("A1", levels[0]), ("A2", levels[1])], style);
    let norm_clicked = toggle(ui, norm, ("story.ui.normalized", "story.ui.normalize_hint"), normalize, theme);
    let ai_clicked = toggle(ui, ai, ("story.ui.sound_assist", "story.ui.sound_assist_hint"), assist, theme);
    let keep_state = assist.filter(|on| *on).map(|_| false);
    let keep_clicked = toggle(ui, keep, ("story.ui.sound_assist_keep", "story.ui.sound_assist_keep_hint"), keep_state, theme);
    norm_clicked.then_some(NORMALIZE).or(ai_clicked.then_some(SOUND_ASSIST)).or(keep_clicked.then_some(SOUND_ASSIST_KEEP))
}

/// One on/off button of the bar (`None`: shown but off); true when clicked.
fn toggle(ui: &mut Ui, place: Rect, (label, hint): (&'static str, &'static str), state: Option<bool>, theme: &qnc_timeline::TimelineTheme) -> bool {
    let mut clicked = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(place).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        ui.spacing_mut().button_padding = Vec2::new(PAD, 1.0);
        let style = qnc_ui_kit::ChromeButtonStyle { text: theme.text, border: theme.border, focus: theme.focus, height: style_height() };
        let button = qnc_ui_kit::chrome_button(ui, qnc_ui_text::text(label), state.is_some(), state.unwrap_or(false), style);
        let button = button.on_hover_text(qnc_ui_text::text(hint));
        if button.has_focus() {
            button.surrender_focus(); // the keyboard stays with the catalog
        }
        clicked = button.clicked_by(PointerButton::Primary);
    });
    clicked
}
