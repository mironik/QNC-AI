//! Things in columns, and things inside one another (folders).

use eframe::egui::{self, pos2, Rect, Response, Sense, Ui, Vec2};

use crate::common::{colour, letters, lit, strong, thin};

/// The names of the columns over a table; every column is equally wide.
pub fn table_head(ui: &mut Ui, names: &[String]) {
    let rect = cells(ui, Sense::hover(), names, "muted").rect;
    ui.painter().hline(rect.x_range(), rect.bottom(), thin("border"));
}

/// A row of a table; the chosen one is raised.
pub fn table_row(ui: &mut Ui, said: &[String], chosen: bool) -> Response {
    let ground = ui.painter().add(egui::Shape::Noop);
    let response = cells(ui, Sense::click(), said, "text");
    if chosen {
        let line = strong("accent");
        ui.painter().set(ground, egui::Shape::rect_filled(response.rect, 0.0, colour("raised")));
        ui.painter().vline(response.rect.left() + line.width / 2.0, response.rect.y_range(), line);
    }
    if response.hovered() {
        ui.painter().rect_filled(response.rect, 0.0, lit("hover"));
    }
    response
}

fn cells(ui: &mut Ui, sense: Sense, said: &[String], ink: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), qnc_style::size("controls.menu_row_height")), sense);
    let wide = rect.width() / said.len().max(1) as f32;
    let pad = qnc_style::size("controls.chrome_pad_x");
    for (number, words) in said.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + wide * number as f32, rect.top()), Vec2::new(wide, rect.height())).shrink2(Vec2::new(pad, 0.0));
        let mut job = egui::text::LayoutJob::simple_singleline(words.clone(), letters(), colour(ink));
        job.wrap = egui::text::TextWrapping::truncate_at_width(cell.width());
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(cell.left(), cell.center().y - galley.size().y / 2.0), galley, colour(ink));
    }
    response
}

/// A thing inside others, `depth` deep; one that holds more has a sign that says whether it is open.
/// The second answer is that the sign was pressed.
pub fn tree_row(ui: &mut Ui, id: egui::Id, depth: usize, holds: Option<bool>, words: &str, chosen: bool) -> (Response, bool) {
    let step = qnc_style::size("space.group");
    let row = crate::list_row(ui, chosen, crate::plain(""));
    let left = row.rect.left() + qnc_style::size("controls.chrome_pad_x") + step * depth as f32;
    let place = Rect::from_center_size(pos2(left + step / 2.0, row.rect.center().y), Vec2::new(step, row.rect.height()));
    let mut turned = false;
    if let Some(open) = holds {
        let press = ui.interact(place, id, Sense::click());
        turned = press.clicked();
        let arm = qnc_style::size("space.tight");
        let at = |x: f32, y: f32| place.center() + Vec2::new(x, y) * arm;
        let sign = if open { vec![at(-1.0, -0.5), at(1.0, -0.5), at(0.0, 0.7)] } else { vec![at(-0.5, -1.0), at(0.7, 0.0), at(-0.5, 1.0)] };
        ui.painter().add(egui::Shape::convex_polygon(sign, colour(if press.hovered() { "text" } else { "muted" }), egui::Stroke::NONE));
    }
    ui.painter_at(row.rect.intersect(ui.clip_rect())).text(pos2(place.right() + qnc_style::size("space.tight"), row.rect.center().y), egui::Align2::LEFT_CENTER, words, letters(), colour("text"));
    (row, turned)
}
