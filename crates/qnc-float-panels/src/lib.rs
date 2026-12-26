//! Panels floating inside the desktop (user 2026-12-26: "rekli smo plovajuci paneli unutar
//! desktopa"; "zapisi to u stilove"). The header or the square of a panel moves it, its
//! edges and corners resize it, a press brings it over the others, and it never leaves the desktop.
//! Where it stands, how large it is and what it lies over are in the user's style (`qnc-style`,
//! `<panel>.x .y .w .h` as shares of the desktop and `.z`), so they are saved under a name, loaded
//! and put back to the original with the colours and sizes. A panel the user never moved stands
//! where its form puts it.
//!
//! A form (Settings, Projects) has a header with its name; a panel inside a form has only a small square in its corner that moves it
//! (user 2026-12-26: "postavke imaju header, jer je to forma.. paneli unutar izjava nemaju jer oni
//! nisu forma nego dio forme"). As in DaVinci Resolve the panels lie side by side with only a thin dark
//! line between them; the square shows while the pointer is over the panel and an edge while it is
//! over the edge. The line between two panels is theirs both: dragged, one grows as the other gives
//! way. What is drawn in a panel is the form's.

use eframe::egui::{self, pos2, vec2, Color32, Id, LayerId, Order, Rect, Sense, Stroke, Ui, Vec2};
use qnc_board::{BoardSizes, Layout};

mod border;
mod tiles;
pub use tiles::{tiles, Tiles};

/// A panel: the name of its place in the style (`qnc-story.monitor`), its title, the place its form
/// gives it.
pub struct Panel<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub place: Rect,
}

/// A panel of a form with the blocks inside it.
pub struct FormPanel {
    pub key: String,
    pub title: String,
    pub place: Rect,
    pub layout: Layout,
}

fn size(name: &str) -> f32 {
    qnc_style::size(&format!("float.{name}"))
}

fn colour(name: &str) -> Color32 {
    let [r, g, b] = qnc_style::colour(name);
    Color32::from_rgb(r, g, b)
}

/// The line around a form of its own; a panel of a form has none.
fn rim(form: bool) -> f32 {
    if form { qnc_style::size("line.thin") } else { 0.0 }
}

fn above(form: bool) -> f32 {
    if form { size("title_height") } else { 0.0 }
}

/// What the frame of a form (`form`) or of a panel of a form takes around its content.
pub fn around(form: bool) -> Vec2 {
    vec2(2.0 * rim(form), above(form) + rim(form))
}

fn body(rect: Rect, form: bool) -> Rect {
    let rim = rim(form);
    Rect::from_min_max(rect.min + vec2(rim, above(form)), rect.max - Vec2::splat(rim))
}

/// A form of its own always lies over the panels of the form under it.
fn layer(key: &str, form: bool) -> LayerId {
    LayerId::new(if form { Order::Foreground } else { Order::Middle }, Id::new(("qnc-float-panel", key)))
}

/// Whether the panel `key` (a `form` of its own or a part of one) is the topmost thing at `at`.
pub fn is_at(ctx: &egui::Context, key: &str, form: bool, at: egui::Pos2) -> bool {
    ctx.layer_id_at(at) == Some(layer(key, form))
}

fn said(key: &str, what: &str) -> Option<f32> {
    qnc_style::panel(&format!("{key}.{what}"))
}

/// Where the panel stands: where the user put it, otherwise its form's place; always in the room.
fn place(key: &str, built: Rect, room: Rect) -> Rect {
    let own = (|| Some([said(key, "x")?, said(key, "y")?, said(key, "w")?, said(key, "h")?]))();
    let rect = own.map_or(built, |[x, y, w, h]| Rect::from_min_size(room.min + vec2(x, y) * room.size(), vec2(w, h) * room.size()));
    fit(rect, room)
}

fn least(room: Rect) -> Vec2 {
    vec2(size("least_width"), size("least_height")).min(room.size())
}

fn fit(rect: Rect, room: Rect) -> Rect {
    let size = rect.size().max(least(room)).min(room.size());
    Rect::from_min_size(rect.min.max(room.min).min(room.max - size), size)
}

fn keep(key: &str, rect: Rect, room: Rect) {
    let (at, size) = ((rect.min - room.min) / room.size(), rect.size() / room.size());
    for (what, value) in [("x", at.x), ("y", at.y), ("w", size.x), ("h", size.y)] {
        qnc_style::move_panel(&format!("{key}.{what}"), value);
    }
}

/// What a drag takes: the whole panel, or sides of it (-1 the left or upper, 1 the right or lower, 0
/// neither).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Whole,
    Side(i8, i8),
}

/// How far `at` is from the nearest of the `lines` it stops at.
fn snap(at: f32, lines: &[f32]) -> f32 {
    let near = size("snap");
    lines.iter().map(|line| line - at).filter(|off| off.abs() <= near).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0)
}

/// The lines an edge stops at along the axis (0 across, 1 down): the desktop's and the other panels'.
fn lines(axis: usize, room: Rect, others: &[Rect]) -> Vec<f32> {
    let gap = size("gap");
    let beside = others.iter().flat_map(|other| [other.min[axis], other.min[axis] - gap, other.max[axis], other.max[axis] + gap]);
    beside.chain([room.min[axis], room.max[axis]]).collect()
}

/// `rect` moved by `by`; near another panel's edge or the desktop's it stays on it.
fn moved(rect: Rect, by: Vec2, room: Rect, others: &[Rect]) -> Rect {
    let to = rect.translate(by);
    let nearer = |a: f32, b: f32| if b == 0.0 || (a != 0.0 && a.abs() <= b.abs()) { a } else { b };
    let [x, y] = [0, 1].map(|axis| {
        let lines = lines(axis, room, others);
        nearer(snap(to.min[axis], &lines), snap(to.max[axis], &lines))
    });
    fit(to.translate(vec2(x, y)), room)
}

/// One panel over the room of the desktop, a form of its own (`form`: a header with its name and a
/// cross) or a part of one (the small square); `others` are the
/// places its edges stop at. Gives what `draw` gave and whether the cross was pressed.
pub fn show<R>(ctx: &egui::Context, room: Rect, panel: &Panel<'_>, others: &[(&str, Rect)], form: bool, draw: impl FnOnce(&mut Ui, Rect) -> R) -> (R, bool) {
    let (rect, layer) = (place(panel.key, panel.place, room), layer(panel.key, form));
    let shown = egui::Area::new(layer.id).order(layer.order).fixed_pos(rect.min).default_size(rect.size()).constrain(false).fade_in(false).show(ctx, |ui| {
        ui.set_clip_rect(rect);
        ui.allocate_rect(rect, Sense::hover());
        ui.painter().rect_filled(rect, 0.0, colour("colors.window.title_bar"));
        let title = Rect::from_min_size(rect.min, vec2(rect.width(), size("title_height")));
        let closed = form && head(ui, title, panel, room, others);
        let body = body(rect, form);
        ui.painter().rect_filled(body, 0.0, ui.visuals().panel_fill);
        let mut inside = ui.new_child(egui::UiBuilder::new().id_salt("body").max_rect(body).layout(egui::Layout::top_down(egui::Align::Min)));
        inside.set_clip_rect(body);
        let answer = draw(&mut inside, body);
        edges(ui, panel, rect, room, others);
        if !form {
            square(ui, panel, rect, room, others);
        }
        // Only what lies over something else needs a line of its own.
        if form || others.iter().any(|(_, other)| other.shrink(1.0).intersects(rect.shrink(1.0))) {
            ui.painter().rect_stroke(rect, 0.0, Stroke::new(qnc_style::size("line.thin"), colour("colors.window.border")), egui::StrokeKind::Inside);
        }
        (answer, closed)
    });
    shown.inner
}

fn head(ui: &mut Ui, title: Rect, panel: &Panel<'_>, room: Rect, others: &[(&str, Rect)]) -> bool {
    let held = ui.interact(title, Id::new((panel.key, "title")), Sense::drag());
    carry(ui, &held, panel, room, others);
    let font = egui::FontId::proportional(size("title_font"));
    ui.painter().text(title.left_center() + vec2(qnc_style::size("space.normal"), 0.0), egui::Align2::LEFT_CENTER, panel.title, font, colour("colors.text"));
    let cross = Rect::from_min_max(pos2(title.max.x - title.height() * 1.4, title.min.y), title.max);
    let press = ui.interact(cross, Id::new((panel.key, "close")), Sense::click());
    if press.hovered() {
        ui.painter().rect_filled(cross, 0.0, colour("colors.window.close_hover"));
    }
    let (at, arm) = (cross.center(), title.height() * 0.17);
    let line = Stroke::new(qnc_style::size("line.thin"), colour("colors.window.close_mark"));
    ui.painter().line_segment([at - Vec2::splat(arm), at + Vec2::splat(arm)], line);
    ui.painter().line_segment([at + vec2(-arm, arm), at + vec2(arm, -arm)], line);
    press.clicked()
}

/// The small square in the upper left corner of a panel of a form.
fn square(ui: &mut Ui, panel: &Panel<'_>, rect: Rect, room: Rect, others: &[(&str, Rect)]) {
    let square = Rect::from_min_size(rect.min, Vec2::splat(size("square")));
    let held = ui.interact(square, Id::new((panel.key, "square")), Sense::drag());
    let on = held.hovered() || held.dragged();
    if on || ui.rect_contains_pointer(rect) {
        ui.painter().rect_filled(square, 0.0, colour(if on { "colors.focus" } else { "colors.window.border" }));
    }
    carry(ui, &held, panel, room, others);
    held.on_hover_text(panel.title);
}

/// The header or the square: a drag moves the panel.
fn carry(ui: &Ui, held: &egui::Response, panel: &Panel<'_>, room: Rect, others: &[(&str, Rect)]) {
    if held.dragged() || held.hovered() {
        ui.ctx().set_cursor_icon(if held.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
    }
    pull(ui, held, panel, Hold::Whole, room, others);
}

fn edges(ui: &mut Ui, panel: &Panel<'_>, rect: Rect, room: Rect, others: &[(&str, Rect)]) {
    use egui::CursorIcon::*;
    let (edge, corner) = (size("edge"), size("edge") * 3.0);
    // The corners after the sides: they lie over their ends.
    for (x, y, cursor) in [(-1, 0, ResizeHorizontal), (1, 0, ResizeHorizontal), (0, -1, ResizeVertical), (0, 1, ResizeVertical), (-1, -1, ResizeNwSe), (1, 1, ResizeNwSe), (1, -1, ResizeNeSw), (-1, 1, ResizeNeSw)] {
        let span = |side: i8, from: f32, to: f32| match (side, x != 0 && y != 0) {
            (-1, _) => from..=from + edge,
            (1, _) => to - edge..=to,
            _ => from..=to,
        };
        let grip = Rect::from_x_y_ranges(span(x, rect.min.x, rect.max.x), span(y, rect.min.y, rect.max.y));
        // A corner is longer along both of its sides.
        let grips = if x != 0 && y != 0 {
            let at = pos2(if x < 0 { rect.min.x } else { rect.max.x }, if y < 0 { rect.min.y } else { rect.max.y });
            let (along, down) = (vec2(-corner * x as f32, -edge * y as f32), vec2(-edge * x as f32, -corner * y as f32));
            vec![Rect::from_two_pos(at, at + along), Rect::from_two_pos(at, at + down)]
        } else {
            vec![grip]
        };
        for (nth, grip) in grips.into_iter().enumerate() {
            let held = ui.interact(grip, Id::new((panel.key, "edge", x, y, nth)), Sense::drag());
            if held.hovered() || held.dragged() {
                ui.ctx().set_cursor_icon(cursor);
                let line = Rect::from_x_y_ranges(edge_line(x, grip.x_range(), rect.x_range()), edge_line(y, grip.y_range(), rect.y_range()));
                ui.painter().rect_filled(line, 0.0, colour("colors.focus"));
            }
            pull(ui, &held, panel, Hold::Side(x, y), room, others);
        }
    }
}

/// The part of a grip that is drawn: the line along the panel's edge.
fn edge_line(side: i8, grip: egui::Rangef, panel: egui::Rangef) -> egui::Rangef {
    let line = qnc_style::size("line.thin") * 2.0;
    match side {
        -1 if grip.span() <= size("edge") => egui::Rangef::new(panel.min, panel.min + line),
        1 if grip.span() <= size("edge") => egui::Rangef::new(panel.max - line, panel.max),
        _ => grip,
    }
}

/// Moves the panel with the drag, from where it stood when it was taken: a stop at an edge does not
/// lose the way the pointer went.
fn pull(ui: &Ui, held: &egui::Response, panel: &Panel<'_>, hold: Hold, room: Rect, others: &[(&str, Rect)]) {
    // The places of all the panels when this one was taken, itself first.
    let from = held.id.with("from");
    if held.drag_started() {
        let all: Vec<Rect> = std::iter::once(place(panel.key, panel.place, room)).chain(others.iter().map(|(_, other)| *other)).collect();
        ui.data_mut(|data| data.insert_temp(from, all));
    }
    if !held.dragged() {
        return;
    }
    let (Some(start), Some(by)) = (ui.data(|data| data.get_temp::<Vec<Rect>>(from)), ui.input(|input| Some(input.pointer.interact_pos()? - input.pointer.press_origin()?))) else { return };
    if by == Vec2::ZERO || start.len() != others.len() + 1 {
        return;
    }
    let now = match hold {
        Hold::Whole => vec![moved(start[0], by, room, &start[1..])],
        Hold::Side(x, y) => border::resized(&start, [x, y], by, room),
    };
    let names = std::iter::once(panel.key).chain(others.iter().map(|(key, _)| *key));
    for ((key, now), was) in names.zip(now).zip(&start) {
        // A panel the drag does not reach stays where its form has it.
        if key == panel.key || now != *was || said(key, "x").is_some() {
            keep(key, now, room);
        }
    }
    ui.ctx().request_repaint();
}

/// The panels of a form in the place `ui` has: `face` gives the faces of their layouts by name,
/// `block` draws a block; the first answer is the form's.
pub fn show_form<R>(ui: &mut Ui, room: Rect, panels: &[FormPanel], face: impl Fn(&str) -> Option<Color32>, mut block: impl FnMut(&mut Ui, &str, Rect) -> Option<R>) -> Option<R> {
    let ctx = ui.ctx().clone();
    let places: Vec<Rect> = panels.iter().map(|panel| place(&panel.key, panel.place, room)).collect();
    let height = |panel: &FormPanel| said(&panel.key, "z").unwrap_or(0.0);
    let mut order: Vec<usize> = (0..panels.len()).collect();
    order.sort_by(|a, b| height(&panels[*a]).total_cmp(&height(&panels[*b])));
    // Another style was loaded: the panels lie over each other as it says.
    let seen = Id::new("qnc-float-panels-style");
    let stamp = qnc_style::version();
    if ctx.data(|data| data.get_temp::<u64>(seen)) != Some(stamp) {
        ctx.data_mut(|data| data.insert_temp(seen, stamp));
        order.iter().for_each(|nth| ctx.move_to_top(layer(&panels[*nth].key, false)));
    }
    // A press brings the panel over those it lies on (egui raises its layer); the style remembers it.
    if let Some(at) = ctx.input(|input| input.pointer.any_pressed().then(|| input.pointer.interact_pos()).flatten()) {
        if let Some(nth) = (0..panels.len()).find(|nth| is_at(&ctx, &panels[*nth].key, false, at)) {
            let under = (0..panels.len()).filter(|other| *other != nth && places[*other].shrink(1.0).intersects(places[nth].shrink(1.0)));
            let top = under.map(|other| height(&panels[other])).fold(f32::MIN, f32::max);
            if top >= height(&panels[nth]) {
                qnc_style::move_panel(&format!("{}.z", panels[nth].key), top + 1.0);
            }
        }
    }
    // The dark line between the panels is the desktop under them.
    ui.painter().rect_filled(room, 0.0, colour("float.split"));
    let mut answer = None;
    for nth in order {
        let panel = &panels[nth];
        let others: Vec<(&str, Rect)> = (0..panels.len()).filter(|other| *other != nth).map(|other| (panels[other].key.as_str(), places[other])).collect();
        let (this, _) = show(&ctx, room, &Panel { key: &panel.key, title: &panel.title, place: panel.place }, &others, false, |ui, _| qnc_board::show_layout(ui, &panel.layout, &face, &mut block));
        answer = answer.or(this);
    }
    answer
}

#[cfg(test)]
mod tests;
