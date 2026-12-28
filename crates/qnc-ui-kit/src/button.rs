//! The buttons of the whole application (user 2026-12-26: "resursi kupe stil iz stilova"): a main one, a
//! plain one, a small one and one that deletes or records. A piece gives the words and the state; the
//! colour, the height, the letters and the space round them come from the style file, never from the piece.

use eframe::egui::{Color32, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType};

use crate::common::{colour, control_corner, thin};
use crate::press_feedback;

/// The proposed action of a row (Uvezi, Spremi): the one that stands out.
pub fn main_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    draw(ui, text, enabled, Look { strong: true, line: Some("accent"), ..Look::plain(false) })
}

/// Every other action; `on` is the chosen side of a switch or what is open.
pub fn button(ui: &mut Ui, text: &str, enabled: bool, on: bool) -> Response {
    draw(ui, text, enabled, Look::plain(on))
}

/// A button inside a row of a list (Uredi, ×), lower and in smaller letters.
pub fn small_button(ui: &mut Ui, text: &str, enabled: bool, on: bool) -> Response {
    draw(ui, text, enabled, Look { small: true, ..Look::plain(on) })
}

/// What deletes or records: in the colour of danger; filled while `on` (it records).
pub fn danger_button(ui: &mut Ui, text: &str, enabled: bool, on: bool) -> Response {
    let (ink, fill) = if on { ("text", Some("danger")) } else { ("danger", None) };
    draw(ui, text, enabled, Look { ink, fill, line: Some("danger"), ..Look::plain(on) })
}

/// A plain button that fills `place` (a head of a window, a bar with fixed places).
pub fn button_in(ui: &mut Ui, place: Rect, text: &str, enabled: bool, on: bool) -> Response {
    let mut inside = ui.new_child(eframe::egui::UiBuilder::new().max_rect(place));
    even_buttons(&mut inside, place.width());
    draw(&mut inside, text, enabled, Look { height: Some(place.height()), ..Look::plain(on) })
}

/// The button beside a search field (Kopiraj): filled, its words quiet.
pub fn filled_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    draw(ui, text, enabled, Look { least: crate::style_standard_action_button_width(), ink: "muted", fill: Some("raised"), line: None, ..Look::plain(false) })
}

/// The colours of a button by their names in the style.
struct Look {
    ink: &'static str,
    fill: Option<&'static str>,
    line: Option<&'static str>,
    small: bool,
    strong: bool,
    least: f32,
    /// Its own height, where a place is given.
    height: Option<f32>,
}

impl Look {
    /// The frame says a button is on, its words stay clear.
    fn plain(on: bool) -> Self {
        Self { ink: "text", fill: None, line: Some(if on { "accent" } else { "border" }), small: false, strong: false, least: 0.0, height: None }
    }
}

/// A row that wants its buttons equally wide says so once (`even_buttons`); alone, a button is as wide as its words.
fn draw(ui: &mut Ui, text: &str, enabled: bool, look: Look) -> Response {
    let height = look.height.unwrap_or_else(|| qnc_style::size(if look.small { "buttons.small_height" } else { "controls.chrome_control_height" }));
    let even = ui.data(|data| data.get_temp::<f32>(ui.unique_id().with(EVEN))).unwrap_or(0.0);
    let pad = if look.height.is_some() { 0.0 } else { qnc_style::size("controls.chrome_pad_x") };
    let inside = ui.add_enabled_ui(enabled, |ui| {
        let words = ui.painter().layout_no_wrap(text.into(), crate::common::letters(), colour(look.ink));
        let wide = (words.size().x + 2.0 * pad).max(even).max(look.least).ceil();
        let (rect, response) = ui.allocate_exact_size(Vec2::new(wide, height), Sense::click());
        let line = look.line.map_or(Stroke::NONE, thin);
        ui.painter().rect(rect, control_corner(), look.fill.map_or(Color32::TRANSPARENT, colour), line, StrokeKind::Inside);
        let at = rect.center() - words.size() / 2.0;
        if look.strong {
            // The letters have one weight: a stronger word is drawn twice, a hair apart.
            ui.painter().galley(at + Vec2::new(qnc_style::size("line.faint"), 0.0), words.clone(), colour(look.ink));
        }
        ui.painter().galley(at, words, colour(look.ink));
        response
    });
    let response = inside.inner;
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    press_feedback(ui, response)
}

const EVEN: &str = "qnc-even-buttons";

/// The buttons added straight to this `ui` from now on are at least `width` wide.
pub fn even_buttons(ui: &mut Ui, width: f32) {
    let id = ui.unique_id().with(EVEN);
    ui.data_mut(|data| data.insert_temp(id, width));
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    #[test]
    fn every_kind_is_as_high_as_the_style_says_whatever_the_form_set() {
        let mut heights = Vec::new();
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.spacing_mut().button_padding = Vec2::new(20.0, 14.0);
                heights = vec![
                    main_button(ui, "a", true).rect.height(),
                    button(ui, "a", true, false).rect.height(),
                    danger_button(ui, "a", true, false).rect.height(),
                    small_button(ui, "a", true, false).rect.height(),
                ];
                assert_eq!(ui.spacing().button_padding, Vec2::new(20.0, 14.0), "the form's own stays");
            });
        });
        let high = qnc_style::size("controls.chrome_control_height");
        assert_eq!(heights, vec![high, high, high, qnc_style::size("buttons.small_height")]);
    }
}
