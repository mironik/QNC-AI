//! The line between panels: an edge dragged takes along the panels that lie on the same line beside it.

use super::*;

/// An edge on the line: the panel, and whether it is its right or lower one.
type Edge = (usize, bool);

/// The panels after the edge of the first is dragged by `by`: `sides` as [`Hold::Side`] says.
pub(crate) fn resized(all: &[Rect], sides: [i8; 2], by: Vec2, room: Rect) -> Vec<Rect> {
    let mut now = all.to_vec();
    for axis in [0, 1] {
        if sides[axis] == 0 {
            continue;
        }
        let line = on_line(all, axis, sides[axis] > 0);
        // How far the line may go: no panel under its least size or out of the desktop.
        let (mut from, mut to) = (f32::MIN, f32::MAX);
        for &(nth, far) in &line {
            let (rect, least) = (all[nth], least(room)[axis]);
            let room_left = (rect.max[axis] - rect.min[axis] - least).max(0.0);
            if far {
                (from, to) = (from.max(-room_left), to.min(room.max[axis] - rect.max[axis]));
            } else {
                (from, to) = (from.max(room.min[axis] - rect.min[axis]), to.min(room_left));
            }
        }
        let beside: Vec<Rect> = (0..all.len()).filter(|nth| line.iter().all(|(on, _)| on != nth)).map(|nth| all[nth]).collect();
        let edge = if sides[axis] > 0 { all[0].max[axis] } else { all[0].min[axis] };
        let moved = by[axis] + snap(edge + by[axis], &lines(axis, room, &beside));
        let moved = moved.max(from).min(to.max(from));
        for (nth, far) in line {
            let edge = if far { &mut now[nth].max } else { &mut now[nth].min };
            edge[axis] += moved;
        }
    }
    now
}

/// The edges that go with the edge of the first panel: those on its line, each touching the next
/// along it. An edge with no panel on its other side goes alone.
fn on_line(all: &[Rect], axis: usize, far: bool) -> Vec<Edge> {
    let gap = size("gap");
    let (near, along) = (gap / 2.0 + 0.6, 1 - axis);
    // Where the line runs, from the edge of a panel on either side of it.
    let line = |nth: usize, far: bool| if far { all[nth].max[axis] + gap / 2.0 } else { all[nth].min[axis] - gap / 2.0 };
    let at = line(0, far);
    let mut found: Vec<Edge> = vec![(0, far)];
    let mut next = 0;
    while let Some(&(nth, _)) = found.get(next) {
        next += 1;
        for other in 0..all.len() {
            let touches = all[other].min[along] <= all[nth].max[along] + near + gap && all[other].max[along] >= all[nth].min[along] - near - gap;
            if !touches || found.iter().any(|(on, _)| *on == other) {
                continue;
            }
            if let Some(side) = [true, false].into_iter().find(|side| (line(other, *side) - at).abs() <= near) {
                found.push((other, side));
            }
        }
    }
    if found.iter().any(|(_, side)| *side != far) { found } else { vec![(0, far)] }
}
