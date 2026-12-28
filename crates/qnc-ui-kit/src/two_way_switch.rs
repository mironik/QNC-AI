use eframe::egui::{self, Color32, Vec2};

/// A pair of modes of equal width, ordered left to right even in an RTL toolbar: two buttons of the one
/// style, the mode in force is the one that is on (`_colours`: the modes have none of their own).
pub fn show_two_way_switch(ui: &mut egui::Ui, labels: [&str; 2], selected: usize, _colours: [Color32; 2]) -> Option<usize> {
    let height = qnc_style::size("controls.chrome_control_height");
    let pad = 2.0 * qnc_style::size("controls.chrome_pad_x");
    let wide = |label: &str| ui.painter().layout_no_wrap(label.into(), crate::common::letters(), Color32::WHITE).size().x + pad;
    let width = labels.iter().fold(qnc_style::size("buttons.switch_side_width"), |width, label| width.max(wide(label)));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(2.0 * width, height), egui::Sense::hover());
    let mut changed = None;
    // The one that is on is drawn last: its frame lies over the line they share.
    for index in [1 - selected.min(1), selected.min(1)] {
        let place = egui::Rect::from_min_size(rect.min + Vec2::new(width * index as f32, 0.0), Vec2::new(width, height));
        ui.push_id(index, |ui| {
            if crate::button_in(ui, place, labels[index], true, index == selected).clicked() && index != selected {
                changed = Some(index);
            }
        });
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Rect;

    #[test]
    fn equal_modes_keep_order_and_geometry_in_both_toolbar_directions() {
        for rtl in [false, true] {
            for labels in [["Novi", "Sve"], ["New", "All"]] {
                let ctx = egui::Context::default();
                let (width, height) = (qnc_style::size("buttons.switch_side_width"), qnc_style::size("controls.chrome_control_height"));
                let paint = |selected, events| {
                    let mut change = None;
                    let mut neighbor = Rect::NOTHING;
                    let output = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                egui::Pos2::ZERO,
                                Vec2::new(400.0, 100.0),
                            )),
                            events,
                            ..Default::default()
                        },
                        |ctx| {
                            egui::CentralPanel::default().show(ctx, |ui| {
                                ui.with_layout(
                                    if rtl {
                                        egui::Layout::right_to_left(egui::Align::Center)
                                    } else {
                                        egui::Layout::left_to_right(egui::Align::Center)
                                    },
                                    |ui| {
                                        change = show_two_way_switch(
                                            ui,
                                            labels,
                                            selected,
                                            [Color32::GREEN, Color32::BLUE],
                                        );
                                        neighbor = ui
                                            .add_sized(
                                                Vec2::new(60.0, height),
                                                egui::Button::new("Next"),
                                            )
                                            .rect;
                                    },
                                );
                            });
                        },
                    );
                    let mut centers = output
                        .shapes
                        .iter()
                        .filter_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if labels.contains(&text.galley.text()) => {
                                Some(text.pos + text.galley.size() / 2.0)
                            }
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    centers.sort_by(|a, b| a.x.total_cmp(&b.x));
                    assert_eq!(centers.len(), 2);
                    let accent = crate::common::colour("accent");
                    let lit = |at: egui::Pos2| output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.stroke.color == accent && rect.rect.contains(at)));
                    for (index, at) in centers.iter().enumerate() {
                        assert_eq!(lit(*at), index == selected, "only the mode in force has the light frame");
                    }
                    if rtl {
                        assert!(
                            neighbor.right() < centers[0].x - 23.0,
                            "neighbor overlaps left mode: {neighbor:?} {centers:?}"
                        );
                    } else {
                        assert!(
                            neighbor.left() > centers[1].x + 23.0,
                            "neighbor overlaps right mode"
                        );
                    }
                    (centers, change)
                };
                let (first, changed) = paint(0, vec![]);
                assert_eq!(first.len(), 2);
                assert!(changed.is_none());
                assert!((first[1].x - first[0].x - width).abs() < 1.0);
                assert!((first[0].y - first[1].y).abs() < 1.0);
                let (second, _) = paint(1, vec![]);
                assert_eq!(first, second, "mode changes cannot resize or move labels");
                let event = |pressed| egui::Event::PointerButton {
                    pos: first[0],
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                paint(1, vec![egui::Event::PointerMoved(first[0]), event(true)]);
                let (_, changed) = paint(1, vec![event(false)]);
                assert_eq!(changed, Some(0), "left mode stays left inside RTL toolbar");
            }
        }
    }
}
