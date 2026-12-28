//! A thing with words of its own: a block of text with what it is at its left, a message, the state of
//! something, a time code and a key of the keyboard.

use eframe::egui::{self, Response, RichText, Sense, StrokeKind, Ui, Vec2};

use crate::common::{colour, control_corner, thin};

/// A block among others: at the left what it is (its first line stands out) and at the right its text.
pub fn text_block(ui: &mut Ui, id: egui::Id, said: &[String], text: &str, chosen: bool) -> Response {
    let drawn = crate::card_frame(chosen).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let label = qnc_style::size("field_row.label_width");
            ui.allocate_ui(Vec2::new(label, 0.0), |ui| {
                ui.vertical(|ui| {
                    ui.set_width(label);
                    ui.spacing_mut().item_spacing.y = qnc_style::size("space.hair");
                    for (number, line) in said.iter().enumerate() {
                        ui.label(if number == 0 { crate::plain(line) } else { crate::small(line) });
                    }
                });
            });
            ui.vertical(|ui| ui.add(egui::Label::new(crate::plain(text)).wrap()));
        });
    });
    ui.interact(drawn.response.rect, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A message: what was done or what is missing, with a line at its left in the colour of what it says.
pub fn message(ui: &mut Ui, text: RichText, ink: &str) {
    let words = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Wrap), ui.available_width() - 2.0 * qnc_style::size("space.normal"), egui::TextStyle::Body);
    let size = Vec2::new(ui.available_width(), words.size().y + 2.0 * qnc_style::size("space.tight"));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, control_corner(), colour("raised"));
    let mark = crate::common::strong(ink);
    ui.painter().vline(rect.left() + mark.width / 2.0, rect.y_range(), mark);
    ui.painter().galley(rect.min + Vec2::new(qnc_style::size("space.normal"), qnc_style::size("space.tight")), words, colour("text"));
}

/// What state a thing is in or what it is about, with how many there are; it may be chosen.
pub fn tag(ui: &mut Ui, text: &str, count: &str, ink: &str, chosen: bool) -> Response {
    let letters = crate::common::letters();
    let words = ui.painter().layout_no_wrap(text.into(), letters.clone(), colour(ink));
    let number = ui.painter().layout_no_wrap(count.into(), letters, colour("muted"));
    let (pad, gap) = (qnc_style::size("space.small"), if count.is_empty() { 0.0 } else { qnc_style::size("space.small") });
    let (rect, response) = ui.allocate_exact_size(Vec2::new(words.size().x + number.size().x + gap + 2.0 * pad, qnc_style::size("buttons.small_height")), Sense::click());
    ui.painter().rect(rect, control_corner(), colour(if chosen { "raised" } else { "surface" }), thin(if chosen { "accent" } else { "border" }), StrokeKind::Inside);
    if response.hovered() {
        ui.painter().rect_filled(rect, control_corner(), crate::common::lit("hover"));
    }
    let y = |high: f32| rect.center().y - high / 2.0;
    ui.painter().galley(egui::pos2(rect.left() + pad, y(words.size().y)), words, colour("text"));
    ui.painter().galley(egui::pos2(rect.right() - pad - number.size().x, y(number.size().y)), number, colour("muted"));
    response
}

/// A time code with what it is; every sign is equally wide, so it stands still while it runs.
pub fn timecode(ui: &mut Ui, label: &str, time: &str, ink: &str) {
    ui.horizontal(|ui| {
        if !label.is_empty() {
            ui.label(crate::muted(label));
        }
        ui.label(egui::RichText::new(time).font(crate::common::digits()).color(colour(ink)));
    });
}

/// The key a deed is on.
pub fn key(ui: &mut Ui, name: &str) {
    let words = ui.painter().layout_no_wrap(name.into(), crate::common::letters(), colour("text"));
    let size = Vec2::new(words.size().x + 2.0 * qnc_style::size("space.small"), qnc_style::size("buttons.small_height"));
    let (rect, _) = ui.allocate_exact_size(size.max(Vec2::splat(size.y)), Sense::hover());
    ui.painter().rect(rect, control_corner(), colour("raised"), thin("focus"), StrokeKind::Inside);
    ui.painter().galley(rect.center() - words.size() / 2.0, words, colour("text"));
}
