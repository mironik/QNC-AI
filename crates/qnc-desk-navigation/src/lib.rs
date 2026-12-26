//! The navigation of the desktop (user 2026-12-26: on top, at the bottom or down a side, as the user
//! chose in Settings). The items are data (`contracts/desk-navigation.json`). Passive: what is chosen
//! comes from outside, a click is answered with the item's action: every item has a system code of its
//! own in the catalog (`contracts/qnc-keyboard-shortcuts.json`), as every button and tab of QNC, so a
//! key, the mouse, a trackpad or a touch call the same action. On top it stands in the title bar, so it
//! takes no row of its own; elsewhere it takes a row or a column of the window.

use eframe::egui::{self, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use qnc_action_event::ActionEvent;
use qnc_desk_place::Place;
use serde::Deserialize;

pub const MODULE_ID: &str = "qnc.module.desk-navigation";

const CONTRACT: &str = include_str!("../../../contracts/desk-navigation.json");
/// The height of the row at the bottom and of an item down a side.
fn style_row() -> f32 {
    qnc_style::size("navigation.row_height")
}
/// The space on each side of a label.
fn style_pad() -> f32 {
    qnc_style::size("navigation.pad")
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Item {
    /// Its action in the catalog.
    pub action_id: String,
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

/// The navigation on top: in `rect` of the title bar. The action of the item clicked.
pub fn in_title_bar(ui: &egui::Ui, rect: Rect, items: &[Item], chosen: Option<&str>, look: &Look) -> Option<ActionEvent> {
    row(ui, rect, items, chosen, look)
}

/// The navigation along the bottom or down a side; on top it draws nothing (it is in the title bar), nor without items.
/// Called before what fills the window.
pub fn beside(ctx: &egui::Context, place: Place, items: &[Item], chosen: Option<&str>, look: &Look) -> Option<ActionEvent> {
    if items.is_empty() {
        return None;
    }
    let frame = egui::Frame::NONE.fill(look.surface);
    let down = |ui: &mut egui::Ui| column(ui, ui.max_rect(), place == Place::Left, items, chosen, look);
    match place {
        Place::Top => None,
        Place::Bottom => egui::TopBottomPanel::bottom("qnc-desk-navigation-bottom").exact_height(style_row()).resizable(false).frame(frame).show(ctx, |ui| row(ui, ui.max_rect(), items, chosen, look)).inner,
        Place::Left => egui::SidePanel::left("qnc-desk-navigation-left").exact_width(width(ctx, items, look)).resizable(false).frame(frame).show(ctx, down).inner,
        Place::Right => egui::SidePanel::right("qnc-desk-navigation-right").exact_width(width(ctx, items, look)).resizable(false).frame(frame).show(ctx, down).inner,
    }
}

fn label_width(ctx: &egui::Context, item: &Item, look: &Look) -> f32 {
    ctx.fonts(|fonts| fonts.layout_no_wrap(item.label.clone(), FontId::proportional(look.font), look.text).size().x) + 2.0 * style_pad()
}

/// The column is as wide as its longest label.
fn width(ctx: &egui::Context, items: &[Item], look: &Look) -> f32 {
    items.iter().map(|item| label_width(ctx, item, look)).fold(0.0, f32::max).ceil()
}

fn row(ui: &egui::Ui, rect: Rect, items: &[Item], chosen: Option<&str>, look: &Look) -> Option<ActionEvent> {
    let (mut left, mut asked) = (rect.left(), None);
    for one in items {
        let place = Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(label_width(ui.ctx(), one, look), rect.height()));
        left = place.right();
        let under = [Pos2::new(place.left() + style_pad(), place.bottom() - 2.0), Pos2::new(place.right() - style_pad(), place.bottom() - 2.0)];
        if item(ui, place, one, chosen == Some(one.action_id.as_str()), under, look) {
            asked = Some(ActionEvent::key(one.action_id.clone()));
        }
    }
    asked
}

/// The mark of the chosen item is on the edge of the window.
fn column(ui: &egui::Ui, rect: Rect, on_left: bool, items: &[Item], chosen: Option<&str>, look: &Look) -> Option<ActionEvent> {
    let mut asked = None;
    for (at, one) in items.iter().enumerate() {
        let place = Rect::from_min_size(rect.min + Vec2::new(0.0, style_row() * at as f32), Vec2::new(rect.width(), style_row()));
        let x = if on_left { place.left() + 1.0 } else { place.right() - 1.0 };
        if item(ui, place, one, chosen == Some(one.action_id.as_str()), [Pos2::new(x, place.top() + 7.0), Pos2::new(x, place.bottom() - 7.0)], look) {
            asked = Some(ActionEvent::key(one.action_id.clone()));
        }
    }
    asked
}

fn item(ui: &egui::Ui, rect: Rect, item: &Item, on: bool, mark: [Pos2; 2], look: &Look) -> bool {
    let response = ui.interact(rect, egui::Id::new(("qnc-desk-navigation", &item.action_id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let colour = if on || response.hovered() { look.text } else { look.muted };
    ui.painter().text(Pos2::new(rect.left() + style_pad(), rect.center().y), egui::Align2::LEFT_CENTER, &item.label, FontId::proportional(look.font), colour);
    if on {
        ui.painter().line_segment(mark, Stroke::new(qnc_style::size("line.strong"), look.mark));
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &item.label));
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style_size() -> Vec2 {
    Vec2::new(qnc_style::size("navigation.size_x"), qnc_style::size("navigation.size_y"))
}

    /// What a click at `pos` answers with the navigation at `place`, and what is left of the window.
    fn click(place: Place, pos: Pos2) -> (Option<String>, Rect) {
        let c = Color32::GRAY;
        let look = Look { surface: c, text: c, muted: c, mark: c, font: 14.0 };
        let items = ["One", "Two", "Three"].map(|name| Item { action_id: name.into(), label: name.into() });
        let (ctx, mut asked, mut left) = (egui::Context::default(), None, Rect::NOTHING);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![], vec![egui::Event::PointerMoved(pos)], vec![press(true)], vec![press(false)]] {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, style_size())), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                asked = asked.take().or(beside(ctx, place, &items, None, &look));
                left = ctx.available_rect();
            });
        }
        (asked.map(|event: ActionEvent| event.action_id), left)
    }

    #[test]
    fn the_navigation_answers_on_the_side_it_stands_on_and_leaves_the_rest_free() {
        let (asked, left) = click(Place::Left, Pos2::new(20.0, style_row() * 1.5));
        assert!(asked.as_deref() == Some("Two") && left.left() > 40.0 && left.right() == style_size().x, "{asked:?} {left}");
        let (asked, left) = click(Place::Right, Pos2::new(style_size().x - 20.0, style_row() * 2.5));
        assert!(asked.as_deref() == Some("Three") && left.left() == 0.0 && left.right() < style_size().x - 40.0, "{asked:?} {left}");
        let (asked, left) = click(Place::Bottom, Pos2::new(20.0, style_size().y - 10.0));
        assert!(asked.as_deref() == Some("One") && left.bottom() <= style_size().y - style_row(), "{asked:?} {left}");
        assert_eq!(click(Place::Top, Pos2::new(20.0, 10.0)), (None, Rect::from_min_size(Pos2::ZERO, style_size())), "on top it is in the title bar");
    }
}
