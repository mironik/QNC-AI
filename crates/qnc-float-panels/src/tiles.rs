//! Where the panels of a form stand before the user moves them: side by side, none over another.

use super::*;

/// The places of the panels as the form has them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tiles {
    pub monitor: Rect,
    /// Under the monitor.
    pub under: Rect,
    pub right: Rect,
    /// A column at the right edge, when the form asked for one.
    pub column: Option<Rect>,
    pub dock: Rect,
}

/// The places in `room` by the measures of the form's board: the monitor keeps its picture shape with
/// the row under it, the dock lies along the bottom. `column` is the width of one more column.
pub fn tiles(room: Rect, sizes: &BoardSizes, column: Option<f32>) -> Tiles {
    let (around, half) = (around(false), size("gap") / 2.0);
    let dock = (sizes.dock_height + around.y + 2.0 * half).min(room.height() * qnc_board::DOCK_MAX_SHARE);
    let (upper, dock) = room.split_top_bottom_at_y(room.max.y - dock);
    let width = (room.width() * sizes.left_ratio).min(room.width() - sizes.right_min_width).max(sizes.left_min_width).min(room.width());
    let (left, right) = upper.split_left_right_at_x(room.min.x + width);
    let picture = sizes.monitor_aspect.map_or(sizes.monitor_height, |aspect| aspect.height(width - around.x - 2.0 * half, upper.height()));
    let monitor = (picture + sizes.head_height + around.y + 2.0 * half).min(left.height() * 0.7);
    let (monitor, under) = left.split_top_bottom_at_y(left.min.y + monitor);
    let (right, column) = match column {
        Some(width) => {
            let (right, column) = right.split_left_right_at_x(right.max.x - (width + around.x + 2.0 * half).min(right.width() * 0.5));
            (right, Some(column.shrink(half)))
        }
        None => (right, None),
    };
    Tiles { monitor: monitor.shrink(half), under: under.shrink(half), right: right.shrink(half), column, dock: dock.shrink(half) }
}
