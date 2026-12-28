//! How far something is: the bar, its row with a name, a count and the cross that stops it, and the chip
//! in the bar of a window.

use eframe::egui::{self, pos2, vec2, Align2, Id, Painter, Rect, Response, Sense, Ui};

use crate::common::{colour, letters, thin};

/// The bar filled to `share`; what was stopped is quiet.
pub fn paint_progress(painter: &Painter, track: Rect, share: f32, stopped: bool) {
    painter.rect_filled(track, 0.0, colour("field"));
    let filled = Rect::from_min_size(track.min, vec2(track.width() * share.clamp(0.0, 1.0), track.height()));
    painter.rect_filled(filled, 0.0, colour(if stopped { "muted" } else { "accent" }));
}

/// The bar as wide as there is room.
pub fn progress(ui: &mut Ui, share: f32) -> Response {
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), qnc_style::size("controls.chrome_control_height")), Sense::hover());
    paint_progress(ui.painter(), Rect::from_center_size(row.center(), vec2(row.width(), qnc_style::size("progress.height"))), share, false);
    response
}

/// One of many: its name, its bar, its count and, while it may be stopped, the cross; true when it was pressed.
pub fn progress_row(ui: &mut Ui, id: Id, name: &str, share: f32, count: &str, stopped: bool, stops: Option<&str>) -> bool {
    let side = qnc_style::size("controls.chrome_control_height");
    let gap = qnc_style::size("field_row.gap");
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), side), Sense::hover());
    let middle = row.center().y;
    let from = row.left() + qnc_style::size("field_row.label_width") + gap;
    let to = (row.right() - side - gap - qnc_style::size("field_row.buttons_width")).max(from);
    let painter = ui.painter_at(row);
    painter.with_clip_rect(Rect::from_x_y_ranges(row.left()..=from - gap, row.y_range())).text(row.left_center(), Align2::LEFT_CENTER, name, crate::common::letters(), colour("muted"));
    paint_progress(&painter, Rect::from_center_size(pos2((from + to) / 2.0, middle), vec2(to - from, qnc_style::size("progress.height"))), share, stopped);
    painter.text(pos2(row.right() - side - gap, middle), Align2::RIGHT_CENTER, count, letters(), colour(if stopped { "muted" } else { "text" }));
    let Some(hint) = stops else { return false };
    let cross = Rect::from_min_max(pos2(row.right() - side, row.top()), row.max);
    crate::icon_button(ui, cross, id, crate::Icon::Close, true).on_hover_text(hint).clicked()
}

/// The chip in the bar of a window: a word and how far it is, at the right of `space`.
pub fn chip(ui: &Ui, space: Rect, id: Id, words: &str, share: f32) -> Response {
    let (height, foot) = (qnc_style::size("work_info.chip_height"), qnc_style::size("progress.foot"));
    let pad = qnc_style::size("controls.chrome_pad_x");
    let place = Rect::from_min_size(pos2(space.right() - pad - qnc_style::size("work_info.chip"), space.center().y - height / 2.0), vec2(qnc_style::size("work_info.chip"), height));
    let response = ui.interact(place, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.painter().rect(place, crate::common::control_corner(), colour("raised"), thin("border"), egui::StrokeKind::Inside);
    if response.hovered() {
        ui.painter().rect_filled(place, crate::common::control_corner(), crate::common::lit("hover"));
    }
    let thick = qnc_style::size("progress.thin");
    let track = Rect::from_min_max(pos2(place.left() + pad, place.bottom() - foot - thick), pos2(place.right() - pad, place.bottom() - foot));
    ui.painter().text(pos2(place.left() + pad, (place.top() + track.top()) / 2.0), Align2::LEFT_CENTER, words, crate::common::menu_letters(), colour("text"));
    paint_progress(ui.painter(), track, share, false);
    response
}
