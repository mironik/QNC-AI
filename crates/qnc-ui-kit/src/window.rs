//! What lies over the desktop: a dialog, the search, the work, a floating form. One ground, one frame, one
//! head with a name and a cross; how it looks is the style's.

use eframe::egui::{self, vec2, Align2, Context, CursorIcon, Id, Order, Rect, Response, Sense, Ui, Vec2};

use crate::common::{colour, letters, strong, thin, window_corner};
use crate::bar::{icon_button, Icon};

/// Where a window over the desktop stands.
pub enum Stands {
    /// In the middle, over a shade.
    Asking,
    Middle,
    /// Its upper right corner.
    Under(egui::Pos2),
}

/// What the frame of a floating form takes at each side.
pub fn window_rim() -> f32 {
    qnc_style::size("line.strong")
}

pub fn window_head_height() -> f32 {
    qnc_style::size("controls.chrome_row_height")
}

/// The ground of a window with its own place.
pub fn window_ground(ui: &Ui, rect: Rect) {
    ui.painter().rect(rect, window_corner(), colour("surface"), strong("focus"), egui::StrokeKind::Inside);
}

/// The frame again, over what was drawn in the window.
pub fn window_frame(ui: &Ui, rect: Rect) {
    ui.painter().rect_stroke(rect, window_corner(), strong("focus"), egui::StrokeKind::Inside);
}

/// The head of the window `rect`: its name and the cross. Gives the head, which is held to move the
/// window, and whether the cross was pressed.
pub fn window_head(ui: &mut Ui, rect: Rect, key: &str, title: &str) -> (Response, bool) {
    let inside = rect.shrink(window_rim());
    let head = Rect::from_min_size(inside.min, vec2(inside.width(), window_head_height()));
    let held = ui.interact(head, Id::new((key, "title")), Sense::drag());
    ui.painter().text(head.left_center() + vec2(qnc_style::size("dialog.margin") - window_rim(), 0.0), Align2::LEFT_CENTER, title, letters(), colour("text"));
    ui.painter().hline(head.x_range(), head.bottom(), thin("border"));
    let cross = Rect::from_min_max(egui::pos2(head.right() - head.height(), head.top()), head.max);
    let closed = icon_button(ui, cross, Id::new((key, "close")), Icon::Close, true).clicked();
    (held, closed)
}

/// A window over the desktop, `size` large inside (no height: as high as what is in it).
pub fn window<R>(ctx: &Context, id: &str, stands: Stands, size: (f32, Option<f32>), add: impl FnOnce(&mut Ui) -> R) -> R {
    let screen = ctx.screen_rect();
    if matches!(stands, Stands::Asking) {
        egui::Area::new(Id::new((id, "shade"))).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(rect, 0.0, crate::dialog_shade());
        });
    }
    let area = egui::Area::new(Id::new(id)).order(Order::Foreground).fade_in(false);
    let area = match stands {
        Stands::Under(corner) => area.pivot(Align2::RIGHT_TOP).fixed_pos(corner),
        _ => area.anchor(Align2::CENTER_CENTER, Vec2::ZERO),
    };
    let asking = matches!(stands, Stands::Asking);
    let shown = area.show(ctx, |ui| {
        crate::dialog_frame()
            .show(ui, |ui| {
                ui.set_width(size.0);
                if let Some(height) = size.1 {
                    ui.set_height(height);
                }
                add(ui)
            })
            .inner
    });
    if asking {
        // A press beside the dialog brings what lies under it up: never over the dialog.
        ctx.move_to_top(shown.response.layer_id);
    }
    shown.inner
}

/// The title of a window and the cross at its right; true when the cross was pressed.
pub fn window_title(ui: &mut Ui, id: &str, title: &str, icon: Icon) -> bool {
    let side = qnc_style::size("controls.chrome_control_height");
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), side), Sense::hover());
    let words = ui.painter().layout_no_wrap(title.into(), crate::common::title_letters(), colour("text"));
    ui.painter().galley(egui::pos2(rect.left(), rect.center().y - words.size().y / 2.0), words, colour("text"));
    let cross = Rect::from_min_size(egui::pos2(rect.right() - side, rect.top()), Vec2::splat(side));
    icon_button(ui, cross, Id::new((id, "close")), icon, icon == Icon::Close).on_hover_cursor(CursorIcon::PointingHand).clicked()
}
