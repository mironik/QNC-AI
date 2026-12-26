use super::*;

const ROOM: Rect = Rect { min: pos2(0.0, 40.0), max: pos2(1600.0, 940.0) };

fn sizes() -> BoardSizes {
    BoardSizes { left_ratio: 0.4, divider_width: 1.0, left_min_width: 300.0, right_min_width: 400.0, monitor_height: 300.0, head_height: 28.0, dock_height: 140.0, monitor_aspect: None }
}

#[test]
fn the_panels_of_a_form_start_side_by_side_inside_the_desktop() {
    let tiles = tiles(ROOM, &sizes(), Some(190.0));
    let all = [tiles.monitor, tiles.under, tiles.right, tiles.column.unwrap(), tiles.dock];
    for (nth, one) in all.iter().enumerate() {
        assert!(ROOM.contains_rect(*one) && one.width() > 100.0 && one.height() > 100.0, "{one:?}");
        assert!(all[nth + 1..].iter().all(|other| !one.intersects(*other)), "{all:?}");
    }
}

#[test]
fn a_panel_stays_in_the_desktop_and_its_edges_stop_at_the_others() {
    let rect = Rect::from_min_size(pos2(200.0, 200.0), vec2(400.0, 300.0));
    let other = Rect::from_min_size(pos2(900.0, 200.0), vec2(300.0, 300.0));
    assert_eq!(moved(rect, vec2(-900.0, -900.0), ROOM, &[]).min, ROOM.min);
    let near = moved(rect, vec2(297.0 - size("gap"), 0.0), ROOM, &[other]);
    assert!((near.max.x - (other.min.x - size("gap"))).abs() < 0.01, "{near:?}");
    let small = border::resized(&[rect], [1, 1], vec2(-900.0, -900.0), ROOM)[0];
    assert_eq!((small.min, small.size()), (rect.min, least(ROOM)));
    let left = border::resized(&[rect], [-1, 0], vec2(-50.0, 70.0), ROOM)[0];
    assert_eq!((left.min, left.max), (pos2(150.0, 200.0), rect.max));
}

#[test]
fn the_square_moves_the_panel_a_corner_resizes_it_and_a_press_brings_it_up() {
    let ctx = egui::Context::default();
    let layout = || Layout { face: None, root: qnc_board::Node::Block { name: "x".into() } };
    let panels = [("test-form.a", 100.0), ("test-form.b", 300.0)].map(|(key, x)| FormPanel { key: key.into(), title: key.into(), place: Rect::from_min_size(pos2(x, 100.0), vec2(300.0, 300.0)), layout: layout() });
    let frame = |events| {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), ROOM.max)), events, ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| show_form(ui, ROOM, &panels, |_| None, |_, _, _| None::<()>));
        });
    };
    let press = |pressed, at| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    let drag = |from: egui::Pos2, to: egui::Pos2| {
        for events in [vec![egui::Event::PointerMoved(from)], vec![press(true, from)], vec![egui::Event::PointerMoved(from + (to - from) / 2.0)], vec![egui::Event::PointerMoved(to)], vec![press(false, to)], vec![]] {
            frame(events);
        }
    };
    let at = |key: &str| place(key, panels[usize::from(key.ends_with('b'))].place, ROOM);
    (0..3).for_each(|_| frame(vec![]));
    let both = pos2(350.0, 300.0);
    assert!(is_at(&ctx, "test-form.b", false, both), "the later panel lies over the first");
    drag(pos2(105.0, 105.0), pos2(105.0, 205.0));
    assert_eq!(at("test-form.a").min.y.round(), 200.0);
    assert_eq!(at("test-form.b"), panels[1].place, "only the panel taken moves");
    assert!(is_at(&ctx, "test-form.a", false, both) && said("test-form.a", "z") == Some(1.0), "the panel pressed is over the other, and the style knows it");
    let before = at("test-form.b");
    drag(before.max - Vec2::splat(1.0), before.max + vec2(99.0, 49.0));
    assert_eq!(at("test-form.b").size().round(), vec2(400.0, 350.0));
}

#[test]
fn a_button_in_a_form_over_the_panels_takes_its_click() {
    let ctx = egui::Context::default();
    let place = Rect::from_min_size(pos2(300.0, 200.0), vec2(500.0, 400.0));
    let mut clicked = false;
    let mut frame = |events| {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), ROOM.max)), events, ..Default::default() };
        let _ = ctx.run(input, |ctx| {
            show(ctx, ROOM, &Panel { key: "test-form.c", title: "c", place }, &[], true, |ui, body| {
                clicked |= ui.interact(Rect::from_min_size(body.min + vec2(50.0, 50.0), vec2(80.0, 30.0)), ui.id().with("b"), Sense::click()).clicked();
            });
        });
    };
    let at = place.min + vec2(80.0, 90.0);
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    for events in [vec![], vec![], vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)], vec![]] {
        frame(events);
    }
    assert!(clicked);
}

#[test]
fn the_line_between_panels_is_dragged_for_all_that_lie_on_it() {
    let tiles = tiles(ROOM, &sizes(), None);
    let all = [tiles.monitor, tiles.under, tiles.right, tiles.dock];
    let wide = border::resized(&all, [1, 0], vec2(100.0, 0.0), ROOM);
    assert_eq!((wide[0].width() - all[0].width(), wide[1].width() - all[1].width(), all[2].width() - wide[2].width()), (100.0, 100.0, 100.0));
    assert_eq!(wide[3], all[3]);
    let tall = border::resized(&all, [0, 1], vec2(0.0, 40.0), ROOM);
    assert_eq!((tall[0].max.y - all[0].max.y, tall[1].min.y - all[1].min.y, tall[2], tall[3]), (40.0, 40.0, all[2], all[3]));
    let most = border::resized(&all, [1, 0], vec2(5000.0, 0.0), ROOM);
    assert!((most[2].width() - least(ROOM).x).abs() < 0.01, "the panel that gives way keeps its least size");
    let up = border::resized(&[all[3], all[0], all[1], all[2]], [0, -1], vec2(0.0, -50.0), ROOM);
    assert_eq!((all[3].min.y - up[0].min.y, all[1].max.y - up[2].max.y, all[2].max.y - up[3].max.y), (50.0, 50.0, 50.0));
}
