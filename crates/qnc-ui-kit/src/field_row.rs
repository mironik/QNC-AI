//! The row of a field, one for the whole application: its label on the left, the field after it and, where
//! the row has them, its buttons in a column on the right. Every label, field and button column stands at the
//! same place in every row of the same width; a row too narrow for its columns shrinks the two at the sides.

use eframe::egui::{Align, Label, Layout, Ui, Vec2};

fn size(name: &str) -> f32 {
    qnc_style::size(&format!("field_row.{name}"))
}

/// How high a row is.
pub fn field_row_height() -> f32 {
    size("height")
}

/// A row `width` wide without buttons: the field takes all after the label and is given its width.
pub fn field_row<R>(ui: &mut Ui, width: f32, label: &str, field: impl FnOnce(&mut Ui, f32) -> R) -> R {
    let (label_w, field_w, _) = columns(width, false);
    line(ui, |ui| {
        label_column(ui, label_w, label);
        field_column(ui, field_w, field)
    })
}

/// A row `width` wide with its buttons at the right, the first one added rightmost.
pub fn field_row_with_buttons<R>(ui: &mut Ui, width: f32, label: &str, field: impl FnOnce(&mut Ui, f32) -> R, buttons: impl FnOnce(&mut Ui)) -> R {
    let (label_w, field_w, buttons_w) = columns(width, true);
    line(ui, |ui| {
        label_column(ui, label_w, label);
        let answer = field_column(ui, field_w, field);
        ui.add_space(size("gap"));
        column(ui, buttons_w, Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = crate::style_standard_action_button_gap();
            buttons(ui);
        });
        answer
    })
}

fn line<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        add(ui)
    })
    .inner
}

fn column<R>(ui: &mut Ui, width: f32, layout: Layout, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = Vec2::new(width, size("height"));
    ui.allocate_ui_with_layout(room, layout, |ui| {
        ui.set_min_size(room);
        ui.set_max_width(width);
        add(ui)
    })
    .inner
}

fn label_column(ui: &mut Ui, width: f32, label: &str) {
    column(ui, width, Layout::left_to_right(Align::Center), |ui| {
        if !label.is_empty() {
            ui.add(Label::new(crate::muted(label).strong()).truncate());
        }
    });
    ui.add_space(size("gap"));
}

fn field_column<R>(ui: &mut Ui, width: f32, field: impl FnOnce(&mut Ui, f32) -> R) -> R {
    column(ui, width, Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = size("gap") / 2.0;
        field(ui, width)
    })
}

/// The widths of the label, the field and the buttons of a row `width` wide.
fn columns(width: f32, buttons: bool) -> (f32, f32, f32) {
    let (label_w, buttons_w) = (size("label_width"), if buttons { size("buttons_width") } else { 0.0 });
    let gaps = size("gap") * if buttons { 2.0 } else { 1.0 };
    let least = size("field_least").min(width / 2.0);
    let sides = (width - gaps - least).max(0.0);
    let scale = (sides / (label_w + buttons_w)).min(1.0);
    let (label_w, buttons_w) = (label_w * scale, buttons_w * scale);
    (label_w, width - gaps - label_w - buttons_w, buttons_w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    #[test]
    fn the_columns_fill_the_row_and_a_narrow_row_shrinks_the_sides() {
        for (width, buttons) in [(800.0, true), (800.0, false), (300.0, true), (200.0, false)] {
            let (label, field, side) = columns(width, buttons);
            let gaps = size("gap") * if buttons { 2.0 } else { 1.0 };
            assert!((label + field + side + gaps - width).abs() < 0.01, "{width} {buttons}");
            assert!(field >= size("field_least").min(width / 2.0) - 0.01, "{width} {buttons}: {field}");
        }
        assert_eq!(columns(800.0, true).0, size("label_width"));
        assert!(columns(300.0, true).0 < size("label_width"));
    }

    #[test]
    fn fields_of_rows_stand_under_each_other_and_the_first_button_is_rightmost() {
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let left = |ui: &mut Ui, _: f32| ui.max_rect().left();
                let plain = field_row(ui, 700.0, "a", left);
                let mut at = Vec::new();
                let long = field_row_with_buttons(ui, 700.0, "a much longer label than there is any room for in its column", left, |ui| {
                    at = vec![crate::main_button(ui, "x", true).rect.right(), crate::button(ui, "y", true, false).rect.right()];
                });
                assert_eq!(plain, long);
                assert!(at[0] > at[1]);
            });
        });
    }
}
