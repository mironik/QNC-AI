//! The user's way through Settings: a panel is moved, the look saved as a style, the original put back
//! and the style loaded again, with the mouse on the real forms.

use eframe::egui::{self, vec2, Pos2, Rect};
use qnc_ai_open::{How, SETTINGS};
use qnc_desk_forms::DeskForms;

struct Desk {
    ctx: egui::Context,
    forms: DeskForms,
    said: Vec<(String, Rect)>,
}

fn words(shape: &egui::Shape, into: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(text) => into.push((text.galley.text().to_string(), text.visual_bounding_rect())),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| words(shape, into)),
        _ => {}
    }
}

impl Desk {
    fn frame(&mut self, events: Vec<egui::Event>) {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1700.0, 1000.0))), events, ..Default::default() };
        let output = self.ctx.clone().run(input, |ctx| {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| self.forms.draw(ui, true));
        });
        self.said.clear();
        output.shapes.iter().for_each(|shape| words(&shape.shape, &mut self.said));
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        let press = |pressed, at| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![egui::Event::PointerMoved(from)], vec![press(true, from)], vec![egui::Event::PointerMoved(to)], vec![press(false, to)], vec![], vec![]] {
            self.frame(events);
        }
    }

    fn at(&self, code: &str) -> Rect {
        let word = qnc_wizard_text::text(code);
        self.said.iter().find(|(said, _)| *said == word).unwrap_or_else(|| panic!("'{word}' is not on the screen: {:?}", self.said.iter().map(|(said, _)| said).collect::<Vec<_>>())).1
    }

    fn click(&mut self, code: &str) {
        let at = self.at(code).center();
        self.drag(at, at);
    }
}

#[test]
fn a_panel_moved_is_saved_in_a_style_put_back_and_loaded_with_it() {
    let root = std::env::temp_dir().join(format!("qnc-desk-style-{}", std::process::id()));
    std::fs::create_dir_all(root.join("data")).unwrap();
    let mut desk = Desk { ctx: egui::Context::default(), forms: DeskForms::new(root.clone()), said: Vec::new() };
    desk.forms.show(SETTINGS, How::Plain);
    (0..4).for_each(|_| desk.frame(vec![]));
    let x = || qnc_style::panel(&format!("{SETTINGS}.x"));
    let head = desk.at("desk.form.qnc-ai-settings").center();
    assert_eq!(x(), None);
    desk.drag(head, head + vec2(-80.0, 40.0));
    let moved = x().expect("the header moves the form");
    desk.click("settings_tab.user");
    desk.click("settings_group.style");
    desk.click("style_view.new_hint");
    desk.frame(vec![egui::Event::Text("Portret".into())]);
    desk.frame(vec![]);
    desk.click("style_view.make");
    assert_eq!(qnc_style::chosen().map(|(_, name)| name).as_deref(), Some("Portret"));
    desk.click("style_view.back");
    assert_eq!((qnc_style::chosen(), x()), (None, None), "the original stands");
    let (own, _) = qnc_style::own_styles(&root);
    qnc_style::choose(&root, Some(&own[0].0)).unwrap();
    assert!((x().unwrap() - moved).abs() < 0.001, "the style brings its panels back");
    desk.frame(vec![]);
    let _ = std::fs::remove_dir_all(&root);
}
