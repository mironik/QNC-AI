//! The form Statements inside the desktop, with the mouse: a statement marked in the text, named, and the
//! form pressed again after its question is gone; IN taken on the timeline opens the zoom.

use eframe::egui::{self, vec2, Pos2, Rect};
use qnc_ai_open::{How, STATEMENTS};
use qnc_desk_forms::DeskForms;

struct Desk {
    ctx: egui::Context,
    forms: DeskForms,
    said: Vec<(String, Rect)>,
    marks: Vec<Rect>,
}

fn look(shape: &egui::Shape, said: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(text) => said.push((text.galley.text().trim().to_string(), text.visual_bounding_rect())),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| look(shape, said)),
        _ => {}
    }
}

impl Desk {
    fn frame(&mut self, events: Vec<egui::Event>) {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1720.0, 1040.0))), events, ..Default::default() };
        let output = self.ctx.clone().run(input, |ctx| {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| self.forms.draw(ui, true));
        });
        self.said.clear();
        output.shapes.iter().for_each(|shape| look(&shape.shape, &mut self.said));
        self.marks = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, .. } if points[0].x == points[1].x && (points[0].y - points[1].y).abs() > 80.0 => Some(Rect::from_two_pos(points[0], points[1])),
            _ => None,
        }).collect();
    }

    /// All of a press in one frame, as a quick click comes.
    fn click(&mut self, at: Pos2) {
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![egui::Event::PointerMoved(at), press(true), press(false)]);
        (0..3).for_each(|_| self.frame(vec![]));
    }

    fn find(&self, words: &str) -> Option<Pos2> {
        self.said.iter().rev().find(|(said, _)| said == words).map(|(_, place)| place.center())
    }

    fn press(&mut self, words: &str) {
        let at = self.find(words).unwrap_or_else(|| panic!("'{words}' is not on the screen"));
        self.click(at);
    }

    fn shows(&self, code: &str) -> bool {
        self.find(&qnc_wizard_text::text(code)).is_some()
    }
}

#[test]
fn a_statement_is_made_and_the_form_answers_after_its_question() {
    let root = std::env::temp_dir().join(format!("qnc-desk-statements-{}", std::process::id()));
    std::fs::create_dir_all(root.join("data")).unwrap();
    let mut desk = Desk { ctx: egui::Context::default(), forms: DeskForms::new(root.clone()), said: Vec::new(), marks: Vec::new() };
    desk.forms.show(STATEMENTS, How::Plain);
    (0..4).for_each(|_| desk.frame(vec![]));
    let speech = qnc_wizard_text::text("resources.speech");
    let words: Vec<&str> = speech.split_whitespace().collect();
    let once = |word: &&&str| words.iter().filter(|other| other == word).count() == 1;
    let own: Vec<String> = words.iter().filter(once).map(|word| word.to_string()).collect();

    desk.press(&own[1]);
    desk.press(&own[3]);
    assert!(desk.shows("statements.marked"));
    desk.press(&qnc_wizard_text::text("story.add_statement"));
    desk.frame(vec![egui::Event::Text("Proba".into())]);
    desk.press(&qnc_wizard_text::text("common.save"));
    assert!(desk.find("Proba").is_some() && !desk.shows("common.save"));

    desk.press(&own[5]);
    assert!(desk.shows("statements.press_last"), "the text answers after the question is gone");
    desk.press(&own[7]);
    assert!(desk.shows("statements.marked"));

    // IN stands between the label of the tracks and the playhead: tried where the marks are drawn.
    let lines = std::mem::take(&mut desk.marks);
    assert!(!lines.is_empty(), "the marks are drawn");
    let opened = lines.iter().any(|line| {
        desk.click(line.center());
        desk.shows("zoom.title")
    });
    assert!(opened, "a mark taken opens the zoom");
    let _ = std::fs::remove_dir_all(&root);
}
