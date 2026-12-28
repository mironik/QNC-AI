//! What was said, sentence by sentence, each in a row of its own; every word can be pressed.

use eframe::egui::{self, pos2, Rect, Sense, Ui, Vec2};

use crate::common::{colour, letters, lit, thin, veil};
use crate::track::{Change, Part};

/// `now` is the word at the playhead, a chosen word is part of what is marked. Gives the word pressed.
pub fn speech(ui: &mut Ui, id: egui::Id, sentences: &[Vec<Part>], now: &str) -> Option<String> {
    let space = ui.painter().layout_no_wrap(" ".into(), letters(), colour("text")).size().x;
    let (line, between) = (qnc_style::size("controls.chrome_control_height"), qnc_style::size("space.tight"));
    let mut pressed = None;
    for sentence in sentences {
        let room = ui.available_width();
        // Where each word stands: the row and how far from its start.
        let (mut row, mut left) = (0, 0.0);
        let mut placed = Vec::with_capacity(sentence.len());
        for word in sentence {
            let galley = ui.painter().layout_no_wrap(word.words.clone(), letters(), colour("text"));
            if left > 0.0 && left + galley.size().x > room {
                (row, left) = (row + 1, 0.0);
            }
            placed.push((row, left, galley.clone()));
            left += galley.size().x + space;
        }
        let (area, _) = ui.allocate_exact_size(Vec2::new(room, line * (row + 1) as f32), Sense::hover());
        for (number, (word, (row, left, galley))) in sentence.iter().zip(&placed).enumerate() {
            let size = Vec2::new(galley.size().x, line);
            let place = Rect::from_min_size(area.min + Vec2::new(*left, line * *row as f32), size);
            let press = ui.interact(place, id.with(&word.code), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if word.chosen {
                // The mark goes on over the space to the next marked word of the same row.
                let on = sentence.get(number + 1).is_some_and(|next| next.chosen) && placed.get(number + 1).is_some_and(|next| next.0 == *row);
                let end = place.right() + if on { space } else { 0.0 };
                let ground = Rect::from_min_max(place.min, pos2(end, place.max.y)).shrink2(Vec2::new(0.0, qnc_style::size("line.thin")));
                ui.painter().rect_filled(ground, 0.0, veil("text_marked"));
            }
            let is_now = word.code == now;
            if is_now {
                ui.painter().rect_filled(place.expand2(Vec2::new(qnc_style::size("space.hair"), 0.0)), 0.0, colour("accent"));
            } else if press.hovered() {
                ui.painter().rect_filled(place, 0.0, lit("hover"));
            }
            let ink = match word.change {
                Change::None => "text",
                Change::Added => "done",
                Change::Gone => "muted",
            };
            let words = ui.painter().layout_no_wrap(word.words.clone(), letters(), colour(if is_now { "bg" } else { ink }));
            ui.painter().galley(pos2(place.left(), place.center().y - words.size().y / 2.0), words, colour("text"));
            if word.change == Change::Gone {
                ui.painter().hline(place.x_range(), place.center().y, thin("danger"));
            }
            if press.clicked() {
                pressed = Some(word.code.clone());
            }
        }
        ui.add_space(between);
    }
    pressed
}
