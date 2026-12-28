//! The bar at the top of a window and what stands in it: the title, the items of the navigation, the
//! buttons in icons. It draws and gives back what was pressed.

use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, Id, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::common::{colour, header_letters, menu_letters, strong};

/// The signs of the buttons, drawn in lines: the same on every system and font.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Search,
    Settings,
    Play,
    Pause,
    /// One picture back and forth.
    Back,
    Forth,
    Add,
    Up,
    Down,
    Minimize,
    Maximize,
    /// Back to the size before.
    Restore,
    Close,
}

impl Icon {
    /// By its name in a board file.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "search" => Icon::Search,
            "settings" => Icon::Settings,
            "play" => Icon::Play,
            "pause" => Icon::Pause,
            "back" => Icon::Back,
            "forth" => Icon::Forth,
            "add" => Icon::Add,
            "up" => Icon::Up,
            "down" => Icon::Down,
            "minimize" => Icon::Minimize,
            "maximize" => Icon::Maximize,
            "restore" => Icon::Restore,
            "close" => Icon::Close,
            _ => return None,
        })
    }
}

/// A button that is only a sign, filling `rect`; the one that closes (`closes`) turns red under the pointer.
pub fn icon_button(ui: &Ui, rect: Rect, id: Id, icon: Icon, closes: bool) -> Response {
    sign_in(ui, rect, id, icon, closes, qnc_style::size("title_bar.icon_arm"), qnc_style::size("line.icon"))
}

/// A sign of the header: a button nobody sees until the pointer is on it. All are of one size
/// (`bar_button_place`), however wide the sign is; the sizes are the style's group `header_icons`.
pub fn header_icon(ui: &Ui, place: Rect, id: Id, icon: Icon, closes: bool) -> Response {
    sign_in(ui, place, id, icon, closes, qnc_style::size("header_icons.icon_arm"), qnc_style::size("header_icons.line"))
}

fn sign_in(ui: &Ui, rect: Rect, id: Id, icon: Icon, closes: bool, arm: f32, line: f32) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let on = response.hovered();
    if on {
        let fill = if closes { colour("window.close_hover") } else { crate::common::lit(if response.is_pointer_button_down_on() { "pressed" } else { "hover" }) };
        ui.painter().rect_filled(rect, crate::common::control_corner(), fill);
    }
    let ink = if on && closes { colour("window.close_mark") } else { colour("text") };
    paint_icon(ui.painter(), rect.center(), icon, arm, Stroke::new(line, ink));
    response
}

/// A sign as a button of a row; on, it has the frame of a button that is on.
pub fn sign_button(ui: &mut Ui, id: Id, icon: Icon, on: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(qnc_style::size("controls.chrome_control_height")), Sense::hover());
    let response = icon_button(ui, rect, id, icon, false);
    ui.painter().rect_stroke(rect, crate::common::control_corner(), crate::common::thin(if on { "accent" } else { "border" }), egui::StrokeKind::Inside);
    response
}

fn paint_icon(painter: &Painter, centre: Pos2, icon: Icon, arm: f32, stroke: Stroke) {
    // The signs are laid out on a square of ten.
    let at = |x: f32, y: f32| centre + vec2(x, y) * arm / 5.0;
    let line = |a: Pos2, b: Pos2| painter.line_segment([a, b], stroke);
    let square = |a: Pos2, b: Pos2| painter.rect_stroke(Rect::from_min_max(a, b), 0.0, stroke, egui::StrokeKind::Middle);
    let circle = |c: Pos2, r: f32| painter.circle_stroke(c, r * arm / 5.0, stroke);
    match icon {
        Icon::Close => {
            line(at(-5.0, -5.0), at(5.0, 5.0));
            line(at(-5.0, 5.0), at(5.0, -5.0));
        }
        Icon::Restore => {
            square(at(-5.0, -3.0), at(3.0, 5.0));
            line(at(-3.0, -5.0), at(5.0, -5.0));
            line(at(5.0, -5.0), at(5.0, 3.0));
        }
        Icon::Maximize => {
            square(at(-5.0, -5.0), at(5.0, 5.0));
        }
        Icon::Minimize => {
            line(at(-5.0, 0.0), at(5.0, 0.0));
        }
        Icon::Play => {
            painter.add(egui::Shape::convex_polygon(vec![at(-3.5, -5.0), at(5.0, 0.0), at(-3.5, 5.0)], stroke.color, Stroke::NONE));
        }
        Icon::Pause => {
            for x in [-4.0, 1.5] {
                painter.rect_filled(Rect::from_min_max(at(x, -5.0), at(x + 2.5, 5.0)), 0.0, stroke.color);
            }
        }
        Icon::Back | Icon::Forth => {
            let way = if icon == Icon::Back { 1.0 } else { -1.0 };
            line(at(2.5 * way, -5.0), at(-2.5 * way, 0.0));
            line(at(-2.5 * way, 0.0), at(2.5 * way, 5.0));
        }
        Icon::Up | Icon::Down => {
            let way = if icon == Icon::Up { 1.0 } else { -1.0 };
            line(at(-5.0, 2.5 * way), at(0.0, -2.5 * way));
            line(at(0.0, -2.5 * way), at(5.0, 2.5 * way));
        }
        Icon::Add => {
            line(at(-5.0, 0.0), at(5.0, 0.0));
            line(at(0.0, -5.0), at(0.0, 5.0));
        }
        Icon::Search => {
            circle(at(-1.5, -1.5), 4.5);
            line(at(1.8, 1.8), at(6.0, 6.0));
        }
        Icon::Settings => {
            circle(centre, 2.5);
            circle(centre, 5.5);
            for tooth in 0..8 {
                let (sin, cos) = (tooth as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(at(cos * 5.5, sin * 5.5), at(cos * 7.5, sin * 7.5));
            }
        }
    }
}

/// The bar of a part of a form (its tabs and buttons): its own ground from edge to edge, a line under it.
/// Gives the room for what stands on it.
pub fn part_bar(ui: &mut Ui) -> Rect {
    ground_row(ui, qnc_style::size("controls.chrome_row_height"), "surface").shrink2(vec2(qnc_style::size("controls.chrome_pad_x"), 0.0))
}

/// The row of the menu under the header: higher than the bar of a part of a form, on a ground of its own, lighter than
/// the header.
pub fn menu_row(ui: &mut Ui) -> Rect {
    ground_row(ui, qnc_style::size("navigation.row_height"), "window.menu_row")
}

fn ground_row(ui: &mut Ui, height: f32, ground: &str) -> Rect {
    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(bar, 0.0, colour(ground));
    let line = crate::common::thin("border");
    ui.painter().hline(bar.x_range(), bar.bottom() - line.width / 2.0, line);
    bar
}

/// The ground of the bar of a window.
pub fn bar_ground() -> egui::Frame {
    egui::Frame::NONE.fill(colour("window.title_bar"))
}

/// The name of the window at the left of its `bar`; gives where it ends.
pub fn bar_title(ui: &Ui, bar: Rect, title: &str) -> f32 {
    let pad = qnc_style::size("navigation.pad");
    ui.painter().text(pos2(bar.left() + pad, bar.center().y), Align2::LEFT_CENTER, title, header_letters(), colour("text")).right() + pad
}

/// The hidden button before the title: a faint dot under the pointer.
pub fn bar_dot(ui: &Ui, bar: Rect, shows: bool) -> bool {
    let place = Rect::from_min_size(bar.left_top(), vec2(qnc_style::size("navigation.pad"), bar.height()));
    let response = ui.interact(place, Id::new("qnc-title-bar-look"), Sense::click());
    if response.hovered() && shows {
        ui.painter().circle_filled(place.center(), qnc_style::size("line.strong"), colour("muted"));
    }
    response.clicked() && shows
}

/// The line round a window that has no frame of the system.
pub fn window_line(ctx: &egui::Context) {
    let line = Stroke::new(qnc_style::size("colors.window.border_width"), colour("window.border"));
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("qnc-window-border"))).rect_stroke(ctx.screen_rect(), 0.0, line, egui::StrokeKind::Inside);
}

/// Where the chosen item of the navigation has its mark: in a bar under it, down a side at the window's edge.
#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    Under,
    Left,
    Right,
}

/// How wide an item of the navigation is.
pub fn nav_item_width(ctx: &egui::Context, label: &str) -> f32 {
    ctx.fonts(|fonts| fonts.layout_no_wrap(label.into(), menu_letters(), Color32::WHITE).size().x) + 2.0 * qnc_style::size("navigation.pad")
}

/// An item of the navigation in `rect`; the chosen one is clear with its mark.
pub fn nav_item(ui: &Ui, rect: Rect, id: Id, label: &str, chosen: bool, mark: Mark) -> bool {
    let response = ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let pad = qnc_style::size("navigation.pad");
    let ink = colour(if chosen || response.hovered() { "text" } else { "muted" });
    ui.painter().text(pos2(rect.left() + pad, rect.center().y), Align2::LEFT_CENTER, label, menu_letters(), ink);
    if chosen {
        let line = strong("accent");
        let (foot, inset, half) = (qnc_style::size("navigation.mark_foot"), qnc_style::size("navigation.mark_inset"), line.width / 2.0);
        let ends = match mark {
            Mark::Under => [pos2(rect.left() + pad, rect.bottom() - foot), pos2(rect.right() - pad, rect.bottom() - foot)],
            Mark::Left => [pos2(rect.left() + half, rect.top() + inset), pos2(rect.left() + half, rect.bottom() - inset)],
            Mark::Right => [pos2(rect.right() - half, rect.top() + inset), pos2(rect.right() - half, rect.bottom() - inset)],
        };
        ui.painter().line_segment(ends, line);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, chosen, label));
    response.clicked()
}

/// The ground of the navigation beside the forms.
pub fn nav_ground() -> egui::Frame {
    egui::Frame::NONE.fill(colour("surface"))
}

/// The ground of the desktop.
pub fn desk_ground() -> egui::Frame {
    egui::Frame::NONE.fill(colour("bg"))
}

/// The small square that moves a panel of a form.
pub fn grip_square(ui: &Ui, rect: Rect, on: bool) {
    ui.painter().rect_filled(rect, crate::common::control_corner(), colour(if on { "text" } else { "focus" }));
}

/// The edge of a panel under the pointer.
pub fn grip_edge(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 0.0, colour("focus"));
}

/// The ground and, where it lies over another, the line of a panel of a form.
pub fn part_ground(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 0.0, colour("bg"));
}

pub fn part_line(ui: &Ui, rect: Rect) {
    ui.painter().rect_stroke(rect, 0.0, crate::common::thin("focus"), egui::StrokeKind::Inside);
}

/// A bar of what is under all the panels: the dark line between them.
pub fn split_ground(ui: &Ui, rect: Rect) {
    let [r, g, b] = qnc_style::colour("float.split");
    ui.painter().rect_filled(rect, 0.0, Color32::from_rgb(r, g, b));
}

/// Where the buttons of a bar stand, from its right edge: all of one size.
pub fn bar_button_place(bar: Rect, from_right: usize) -> Rect {
    let width = qnc_style::size("header_icons.button_width");
    Rect::from_min_size(pos2(bar.right() - width * (from_right as f32 + 1.0), bar.top()), Vec2::new(width, bar.height()))
}
