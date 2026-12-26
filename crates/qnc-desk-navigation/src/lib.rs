//! The navigation of the desktop (user 2026-12-26: on top, at the bottom or down a side, as the user
//! chose in Settings). The items are data (`contracts/desk-navigation.json`). Passive: what is chosen
//! comes from outside, a click is answered with the item. On top it stands in the title bar, so it
//! takes no row of its own; elsewhere it takes a row or a column of the window.

use eframe::egui::{self, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use qnc_desk_place::Place;
use serde::Deserialize;

pub const MODULE_ID: &str = "qnc.module.desk-navigation";

const CONTRACT: &str = include_str!("../../../contracts/desk-navigation.json");
/// The height of the row at the bottom and of an item down a side.
const ROW: f32 = 34.0;
/// The space on each side of a label.
const PAD: f32 = 14.0;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Item {
    pub id: String,
    pub label: String,
}

/// The items of the navigation, in the language of the application.
pub fn items() -> Result<Vec<Item>, String> {
    #[derive(Deserialize)]
    struct Contract {
        items: Vec<Item>,
    }
    let contract: Contract = serde_json::from_value(qnc_ui_text::resolve_contract(CONTRACT)?).map_err(|error| format!("contracts/desk-navigation.json: {error}"))?;
    Ok(contract.items)
}

/// The colours and the size of the labels, from the theme.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub mark: Color32,
    pub font: f32,
}

/// The navigation on top: in `rect` of the title bar. The item clicked, by its place in `items`.
pub fn in_title_bar(ui: &egui::Ui, rect: Rect, items: &[Item], chosen: usize, look: &Look) -> Option<usize> {
    row(ui, rect, items, chosen, look)
}

/// The navigation along the bottom or down a side; on top it draws nothing (it is in the title bar).
/// Called before what fills the window.
pub fn beside(ctx: &egui::Context, place: Place, items: &[Item], chosen: usize, look: &Look) -> Option<usize> {
    let frame = egui::Frame::NONE.fill(look.surface);
    let down = |ui: &mut egui::Ui| column(ui, ui.max_rect(), place == Place::Left, items, chosen, look);
    match place {
        Place::Top => None,
        Place::Bottom => egui::TopBottomPanel::bottom("qnc-desk-navigation-bottom").exact_height(ROW).resizable(false).frame(frame).show(ctx, |ui| row(ui, ui.max_rect(), items, chosen, look)).inner,
        Place::Left => egui::SidePanel::left("qnc-desk-navigation-left").exact_width(width(ctx, items, look)).resizable(false).frame(frame).show(ctx, down).inner,
        Place::Right => egui::SidePanel::right("qnc-desk-navigation-right").exact_width(width(ctx, items, look)).resizable(false).frame(frame).show(ctx, down).inner,
    }
}

fn label_width(ctx: &egui::Context, item: &Item, look: &Look) -> f32 {
    ctx.fonts(|fonts| fonts.layout_no_wrap(item.label.clone(), FontId::proportional(look.font), look.text).size().x) + 2.0 * PAD
}

/// The column is as wide as its longest label.
fn width(ctx: &egui::Context, items: &[Item], look: &Look) -> f32 {
    items.iter().map(|item| label_width(ctx, item, look)).fold(0.0, f32::max).ceil()
}

fn row(ui: &egui::Ui, rect: Rect, items: &[Item], chosen: usize, look: &Look) -> Option<usize> {
    let (mut left, mut asked) = (rect.left(), None);
    for (at, one) in items.iter().enumerate() {
        let place = Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(label_width(ui.ctx(), one, look), rect.height()));
        left = place.right();
        let under = [Pos2::new(place.left() + PAD, place.bottom() - 2.0), Pos2::new(place.right() - PAD, place.bottom() - 2.0)];
        if item(ui, place, one, at == chosen, under, look) {
            asked = Some(at);
        }
    }
    asked
}

/// The mark of the chosen item is on the edge of the window.
fn column(ui: &egui::Ui, rect: Rect, on_left: bool, items: &[Item], chosen: usize, look: &Look) -> Option<usize> {
    let mut asked = None;
    for (at, one) in items.iter().enumerate() {
        let place = Rect::from_min_size(rect.min + Vec2::new(0.0, ROW * at as f32), Vec2::new(rect.width(), ROW));
        let x = if on_left { place.left() + 1.0 } else { place.right() - 1.0 };
        if item(ui, place, one, at == chosen, [Pos2::new(x, place.top() + 7.0), Pos2::new(x, place.bottom() - 7.0)], look) {
            asked = Some(at);
        }
    }
    asked
}

fn item(ui: &egui::Ui, rect: Rect, item: &Item, on: bool, mark: [Pos2; 2], look: &Look) -> bool {
    let response = ui.interact(rect, egui::Id::new(("qnc-desk-navigation", &item.id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let colour = if on || response.hovered() { look.text } else { look.muted };
    ui.painter().text(Pos2::new(rect.left() + PAD, rect.center().y), egui::Align2::LEFT_CENTER, &item.label, FontId::proportional(look.font), colour);
    if on {
        ui.painter().line_segment(mark, Stroke::new(2.0_f32, look.mark));
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &item.label));
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::new(1000.0, 600.0);

    /// What a click at `pos` answers with the navigation at `place`, and what is left of the window.
    fn click(place: Place, pos: Pos2) -> (Option<usize>, Rect) {
        let c = Color32::GRAY;
        let look = Look { surface: c, text: c, muted: c, mark: c, font: 14.0 };
        let (ctx, items, mut asked, mut left) = (egui::Context::default(), items().unwrap(), None, Rect::NOTHING);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![], vec![egui::Event::PointerMoved(pos)], vec![press(true)], vec![press(false)]] {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                asked = asked.or(beside(ctx, place, &items, 0, &look));
                left = ctx.available_rect();
            });
        }
        (asked, left)
    }

    #[test]
    fn the_navigation_answers_on_the_side_it_stands_on_and_leaves_the_rest_free() {
        let (asked, left) = click(Place::Left, Pos2::new(20.0, ROW * 1.5));
        assert!(asked == Some(1) && left.left() > 40.0 && left.right() == SIZE.x, "{asked:?} {left}");
        let (asked, left) = click(Place::Right, Pos2::new(SIZE.x - 20.0, ROW * 2.5));
        assert!(asked == Some(2) && left.left() == 0.0 && left.right() < SIZE.x - 40.0, "{asked:?} {left}");
        let (asked, left) = click(Place::Bottom, Pos2::new(20.0, SIZE.y - 10.0));
        assert!(asked == Some(0) && left.bottom() <= SIZE.y - ROW, "{asked:?} {left}");
        assert_eq!(click(Place::Top, Pos2::new(20.0, 10.0)), (None, Rect::from_min_size(Pos2::ZERO, SIZE)), "on top it is in the title bar");
    }
}
