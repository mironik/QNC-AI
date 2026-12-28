//! What things lie on and what is chosen among them: the frame of a panel and of a card, the drop-down
//! menu, the row of a list and the line between two parts. All from the style file.

use eframe::egui::{self, Frame, Margin, Response, RichText, Sense, Stroke, Ui, Vec2, WidgetText};

use crate::common::{colour, control_corner, strong, thin};

/// The frame of a part of a form.
pub fn panel_frame() -> Frame {
    Frame::NONE.fill(colour("surface")).stroke(thin("border")).inner_margin(qnc_style::size("space.normal"))
}

/// The frame of one thing among many (a statement, a shot, a block); `chosen` stands out.
pub fn card_frame(chosen: bool) -> Frame {
    let (fill, line) = if chosen { (colour("raised"), Stroke::new(qnc_style::size("line.medium"), colour("focus"))) } else { (colour("surface"), thin("border")) };
    let margin = Margin::symmetric(qnc_style::size("card.margin") as i8, qnc_style::size("card.margin_y") as i8);
    Frame::NONE.fill(fill).stroke(line).corner_radius(control_corner()).inner_margin(margin)
}

/// The line between two parts, as wide as there is room.
pub fn rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), qnc_style::size("line.thin")), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, thin("border"));
}


/// The drop-down menu, `width` wide: `shown` is what is chosen now, `items` say their name and whether
/// they are the chosen one. Gives the menu and the item just picked.
pub fn menu<T: Into<WidgetText>>(ui: &mut Ui, id: impl std::hash::Hash, width: f32, shown: impl Into<String>, items: impl IntoIterator<Item = (bool, T)>) -> (Response, Option<usize>) {
    let before = ui.style().clone();
    let pad = qnc_style::size("controls.chrome_pad_x");
    ui.spacing_mut().button_padding = Vec2::new(pad, 0.0);
    ui.spacing_mut().interact_size.y = qnc_style::size("controls.chrome_control_height");
    let visuals = ui.visuals_mut();
    // Shut it is a field, open it lies over the form.
    let field = visuals.extreme_bg_color;
    for state in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active, &mut visuals.widgets.open] {
        state.weak_bg_fill = field;
    }
    visuals.window_fill = colour("raised");
    visuals.window_stroke = thin("focus");
    let mut picked = None;
    let drawn = egui::ComboBox::from_id_salt(id).width(width).truncate().selected_text(crate::plain(shown)).show_ui(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (index, (chosen, name)) in items.into_iter().enumerate() {
            if row(ui, chosen, name.into(), qnc_style::size("controls.menu_row_height")).clicked() {
                picked = Some(index);
                ui.close_menu();
            }
        }
    });
    ui.set_style(before);
    (drawn.response, picked)
}

/// A row of a list, as wide as there is room; the chosen one is raised with a line at its left, the one
/// under the pointer a little lit.
pub fn list_row(ui: &mut Ui, chosen: bool, text: RichText) -> Response {
    row(ui, chosen, text.into(), qnc_style::size("controls.chrome_control_height"))
}

fn row(ui: &mut Ui, chosen: bool, text: WidgetText, height: f32) -> Response {
    let pad = Vec2::new(qnc_style::size("controls.chrome_pad_x"), 0.0);
    let words = text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body);
    let width = ui.available_width().max(if ui.available_width().is_finite() { 0.0 } else { words.size().x });
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if chosen {
        ui.painter().rect_filled(rect, control_corner(), colour("raised"));
        let mark = strong("accent");
        ui.painter().vline(rect.left() + mark.width / 2.0, rect.y_range(), mark);
    }
    if response.hovered() {
        ui.painter().rect_filled(rect, control_corner(), crate::common::lit("hover"));
    }
    let inner = rect.shrink2(pad);
    let at = egui::pos2(inner.left(), inner.center().y - words.size().y / 2.0);
    ui.painter().with_clip_rect(inner.intersect(ui.clip_rect())).galley(at, words, colour("text"));
    response
}

/// A tab in words: the chosen one clear with a line under it, the one under the pointer clear.
pub fn tab(ui: &mut Ui, text: &str, chosen: bool) -> Response {
    let letters = crate::common::letters();
    let width = ui.painter().layout_no_wrap(text.into(), letters.clone(), colour("text")).size().x;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, qnc_style::size("controls.chrome_control_height")), Sense::click());
    let ink = colour(if chosen || response.hovered() { "text" } else { "muted" });
    ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, text, letters, ink);
    if chosen {
        let line = strong("accent");
        ui.painter().hline(rect.x_range(), rect.bottom() - line.width / 2.0, line);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, chosen, text));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
