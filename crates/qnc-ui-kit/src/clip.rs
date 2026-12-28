//! A clip among clips and a picture (user 2026-12-27: "nedostaje stil i resursi za media pool, za timeline,
//! za monitor, za prikaz prijepisa"). They draw what they are given and know no form.

use eframe::egui::{self, load::SizedTexture, pos2, Color32, Rect, Response, Sense, StrokeKind, Ui, Vec2};

use crate::common::{colour, control_corner, lit, thin, veil};

/// How far one part of a clip is, as a dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dot {
    Waiting,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Clip<'a> {
    pub name: &'a str,
    pub time: &'a str,
    pub picture: Option<SizedTexture>,
    pub dots: &'a [Dot],
    pub chosen: bool,
    /// With a box to tick, and whether it is ticked.
    pub tick: Option<bool>,
    pub off: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipPress {
    Clip,
    Tick,
}

/// How wide the cards are so that whole rows of them fill the room `ui` has.
pub fn clip_width(ui: &Ui) -> f32 {
    let (least, gap, room) = (qnc_style::size("media_card.width"), qnc_style::size("media_card.gap"), ui.available_width());
    let cards = ((room + gap) / (least + gap)).floor().max(1.0);
    ((room - gap * (cards - 1.0)) / cards).floor().max(least.min(room))
}

/// The card of a clip: its picture, under it the name, the dots and the time.
pub fn clip_card(ui: &mut Ui, id: egui::Id, clip: &Clip<'_>, width: f32) -> Option<ClipPress> {
    let foot = qnc_style::size("media_card.text_height");
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, (width * 9.0 / 16.0).round() + foot), Sense::hover());
    let sense = if clip.off { Sense::hover() } else { Sense::click() };
    let card = ui.interact(rect, id, sense);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, control_corner(), colour("raised"));
    let (over, under) = rect.split_top_bottom_at_y(rect.bottom() - foot);
    paint_picture(ui, over, clip.picture, clip.off);
    let inner = under.shrink2(Vec2::new(qnc_style::size("space.normal"), 0.0));
    let letters = crate::common::letters();
    let time = painter.text(inner.right_center(), egui::Align2::RIGHT_CENTER, clip.time, letters.clone(), colour("muted"));
    let (dot, step) = (qnc_style::size("media_card.dot"), qnc_style::size("media_card.dot_step"));
    let mut left = time.left() - qnc_style::size("space.normal");
    for state in clip.dots.iter().rev() {
        let ink = match state {
            Dot::Waiting => "media.dot_pending",
            Dot::Ready => "media.dot_original_ready",
            Dot::Failed => "media.dot_error",
        };
        painter.circle_filled(pos2(left - dot, inner.center().y), dot, colour(ink));
        left -= step;
    }
    let room = Rect::from_min_max(inner.min, pos2(left - dot, inner.bottom()));
    let mut words = egui::text::LayoutJob::simple_singleline(clip.name.into(), letters, colour(if clip.off { "muted" } else { "text" }));
    words.wrap = egui::text::TextWrapping::truncate_at_width(room.width().max(0.0));
    let words = painter.layout_job(words);
    painter.galley(pos2(room.left(), room.center().y - words.size().y / 2.0), words, colour("text"));
    // The box to tick stands on the picture, so it has a ground of its own.
    let ticked = clip.tick.filter(|_| !clip.off).is_some_and(|on| {
        let side = qnc_style::size("controls.check_size");
        let place = {
            let pad = qnc_style::size("media_card.check_pad");
            Rect::from_min_size(pos2(over.left() + pad, over.bottom() - pad - side), Vec2::splat(side))
        };
        let press = ui.interact(place.expand(qnc_style::size("space.tight")), id.with("tick"), Sense::click());
        let rim = if on || press.hovered() { colour("media.check_on") } else { veil("card.check_off_rim") };
        let fill = if on { colour("media.check_on") } else { veil("card.check_off") };
        painter.rect(place, qnc_style::size("media_card.check_corner"), fill, egui::Stroke::new(qnc_style::size("line.medium"), rim), StrokeKind::Inside);
        if on {
            crate::feedback::tick_mark(&painter, place);
        }
        press.clicked()
    });
    if card.hovered() && !clip.off {
        painter.rect_filled(rect, control_corner(), lit("hover"));
    }
    let rim = if clip.chosen { crate::common::strong("danger") } else { thin("border") };
    painter.rect_stroke(rect, control_corner(), rim, StrokeKind::Inside);
    if ticked {
        return Some(ClipPress::Tick);
    }
    card.clicked().then_some(ClipPress::Clip)
}

/// A picture as wide as there is room, 16:9; without one the place says `none`. `over` stands on it at the foot.
/// `taken` it is in the hand of the user (red), `quiet` it is not the one in use.
pub fn picture(ui: &mut Ui, shown: Option<SizedTexture>, none: &str, over: &str, taken: bool, quiet: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, (width * 9.0 / 16.0).round()), Sense::click());
    paint_picture(ui, rect, shown, quiet);
    if shown.is_none() {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, none, crate::common::letters(), colour("muted"));
    }
    if !over.is_empty() {
        let letters = crate::common::letters();
        let words = ui.painter().layout_no_wrap(over.into(), letters, colour("text"));
        let pad = Vec2::new(qnc_style::size("space.normal"), qnc_style::size("space.thin"));
        let ground = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - words.size().y / 2.0 - pad.y - qnc_style::size("space.normal")), words.size() + 2.0 * pad);
        ui.painter().rect_filled(ground, control_corner(), veil("timeline.in_out_dim"));
        ui.painter().galley(ground.min + pad, words, colour("text"));
    }
    if taken {
        ui.painter().rect_stroke(rect, control_corner(), crate::common::strong("timeline.cut"), StrokeKind::Inside);
    }
    response
}

/// The picture whole inside its place, the rest empty.
pub(crate) fn paint_picture(ui: &Ui, place: Rect, shown: Option<SizedTexture>, off: bool) {
    ui.painter().rect_filled(place, 0.0, colour("field"));
    let Some(shown) = shown else { return };
    let share = (place.width() / shown.size.x).min(place.height() / shown.size.y);
    let tint = if off { Color32::from_gray(qnc_style::size("state.flash") as u8) } else { Color32::WHITE };
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().image(shown.id, Rect::from_center_size(place.center(), shown.size * share), whole, tint);
}
