//! What stands in the header beside its title and buttons, and the times in the row of the menu under it (user
//! 2026-12-28: "dodaj sve"): the steps back and forth, the name of the story, Online with its number, the work behind
//! as a pie. They draw what they are given and give back what was pressed; every size and colour is the style's.

use eframe::egui::{self, pos2, vec2, Align2, CursorIcon, FontId, Id, Rect, Response, Sense, Shape, Stroke, Ui};

use crate::common::{colour, header_letters, letters, menu_letters, thin};
use crate::{header_icon, Icon};

fn part(name: &str) -> f32 {
    qnc_style::size(&format!("header_parts.{name}"))
}

/// Words in the middle of `bar`'s height, from `x` to the right or (`ends`) up to it; the other end of them.
fn say(ui: &Ui, bar: Rect, x: f32, ends: bool, text: &str, font: FontId, ink: &str) -> f32 {
    let side = if ends { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
    let place = ui.painter().text(pos2(x, bar.center().y), side, text, font, colour(ink));
    if ends { place.left() } else { place.right() }
}

/// Which way the user goes through the steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Back,
    Forth,
}

/// The steps from `left` on: an arrow back, the step that is open, an arrow forth and, muted, the step it leads to.
/// Gives what was pressed and where the steps end.
pub fn header_steps(ui: &Ui, bar: Rect, left: f32, id: Id, now: &str, next: &str) -> (Option<Step>, f32) {
    let (gap, wide) = (part("step_gap"), part("arrow_width"));
    let mut asked = None;
    let mut arrow = |x: f32, icon: Icon, step: Step| {
        let place = Rect::from_min_size(pos2(x, bar.top()), vec2(wide, bar.height()));
        if header_icon(ui, place, id.with(icon as u8), icon, false).clicked() {
            asked = Some(step);
        }
        place.right() + gap
    };
    let x = arrow(left - gap, Icon::Back, Step::Back);
    let x = say(ui, bar, x, false, now, header_letters(), "text") + gap;
    let x = arrow(x, Icon::Forth, Step::Forth);
    (asked, say(ui, bar, x, false, next, header_letters(), "muted"))
}

/// The name of the story in the middle of the header, a little dimmed; only when the steps reach that far, after them.
pub fn header_name(ui: &Ui, bar: Rect, after: f32, name: &str) {
    let name = ui.painter().layout_no_wrap(name.to_owned(), header_letters(), colour("header_name"));
    let place = pos2(name_left(bar, after, name.size().x), bar.center().y - name.size().y / 2.0);
    ui.painter().galley(place, name, colour("header_name"));
}

fn name_left(bar: Rect, after: f32, wide: f32) -> f32 {
    (bar.center().x - wide / 2.0).max(after + qnc_style::size("navigation.pad"))
}

/// Who is online: the word and the number, left of `place` (the sign it stands beside). A button nobody sees.
pub fn header_online(ui: &Ui, bar: Rect, place: Rect, id: Id, word: &str, count: usize) -> Response {
    let right = place.left() - part("online_right");
    let x = say(ui, bar, right, true, &count.to_string(), header_letters(), "text");
    let left = say(ui, bar, x - part("online_gap"), true, word, header_letters(), "muted");
    ui.interact(Rect::from_x_y_ranges(left..=right, bar.y_range()), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand)
}

/// How far the gear reaches from its middle, in arms of a sign.
const GEAR: f32 = 1.5;

/// The work behind as a pie in `place` (one of the header's buttons): what is done, what is left and the number of
/// hundredths. It is as large as the gear, never larger.
pub fn header_work(ui: &Ui, place: Rect, id: Id, share: f32) -> Response {
    let rim: Stroke = thin("header_work.rim");
    let (middle, wide) = (place.center(), qnc_style::size("header_icons.icon_arm") * GEAR - rim.width / 2.0);
    let response = ui.interact(place, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter().rect_filled(place, crate::common::control_corner(), crate::common::lit("hover"));
    }
    let share = share.clamp(0.0, 1.0);
    // The smaller part lies over the larger one: a slice up to half of the pie has no inward corner.
    let (under, over, from, to) = if share >= 0.5 { ("done", "left", share, 1.0) } else { ("left", "done", 0.0, share) };
    ui.painter().circle_filled(middle, wide, colour(&format!("header_work.{under}")));
    if to > from {
        const STEPS: usize = 40;
        let edge = (0..=STEPS).map(|at| {
            let turn = std::f32::consts::TAU * (from + (to - from) * at as f32 / STEPS as f32 - 0.25);
            middle + vec2(turn.cos(), turn.sin()) * wide
        });
        let slice = std::iter::once(middle).chain(edge).collect();
        ui.painter().add(Shape::convex_polygon(slice, colour(&format!("header_work.{over}")), Stroke::NONE));
    }
    ui.painter().circle_stroke(middle, wide, rim);
    let number = hundredths(share);
    ui.painter().text(middle, Align2::CENTER_CENTER, number, letters(), colour("text"));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{number} %")));
    response
}

/// Two digits at most: three do not fit, and work that is all done is not shown.
fn hundredths(share: f32) -> u8 {
    ((share * 100.0).floor() as u8).min(99)
}

/// A time in the row of the menu: its name, the time and the colour of the time in the style.
pub struct MenuTime<'a> {
    pub name: &'a str,
    pub time: &'a str,
    pub ink: &'a str,
}

/// The times at the right end of the row of the menu, in the order given.
pub fn menu_times(ui: &Ui, bar: Rect, times: &[MenuTime<'_>]) {
    let mut x = bar.right() - qnc_style::size("navigation.pad");
    for one in times.iter().rev() {
        x = say(ui, bar, x, true, one.time, menu_letters(), one.ink) - part("time_gap");
        x = say(ui, bar, x, true, one.name, menu_letters(), "muted") - part("times_gap");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pie_says_two_digits_at_most() {
        assert_eq!([0.0, 0.914, 0.999, 1.0].map(hundredths), [0, 91, 99, 99]);
    }

    #[test]
    fn the_name_stands_in_the_middle_or_after_the_steps() {
        let bar = Rect::from_min_size(pos2(0.0, 0.0), vec2(1700.0, 40.0));
        assert_eq!(name_left(bar, 300.0, 200.0), 750.0);
        assert_eq!(name_left(bar, 900.0, 200.0), 900.0 + qnc_style::size("navigation.pad"));
    }

    /// Every part draws from the style with any share, and the arrows give their step.
    #[test]
    fn the_arrows_of_the_steps_give_their_step() {
        let ctx = egui::Context::default();
        let bar = Rect::from_min_size(pos2(0.0, 0.0), vec2(1700.0, qnc_style::size("title_bar.height")));
        let mut asked = None;
        let at = pos2(100.0 - part("step_gap") + part("arrow_width") / 2.0, bar.center().y);
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)]] {
            let _ = ctx.run(egui::RawInput { events, screen_rect: Some(bar), ..Default::default() }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let (step, end) = header_steps(ui, bar, 100.0, Id::new("steps"), "Pisanje", "Snimanje");
                    asked = asked.or(step);
                    header_name(ui, bar, end, "Prilog");
                    let place = Rect::from_min_size(pos2(1400.0, 0.0), vec2(44.0, bar.height()));
                    for share in [0.0, 0.3, 0.5, 0.91, 1.0] {
                        header_work(ui, place, Id::new(("work", (share * 100.0) as u8)), share);
                    }
                    header_online(ui, bar, place, Id::new("online"), "Online", 6);
                    menu_times(ui, bar, &[MenuTime { name: "Preostalo", time: "1:15", ink: "done" }]);
                });
            });
        }
        assert_eq!(asked, Some(Step::Back));
    }
}
