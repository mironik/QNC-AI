use super::*;
use qnc_ui_board::Value;

/// Every code and value name the files use has its words, and the form is drawn.
#[test]
fn the_form_is_drawn_from_its_file_with_words_of_the_dictionary() {
    let whole: serde_json::Value = serde_json::from_str(FORM).unwrap();
    for code in codes(&whole) {
        assert!(qnc_wizard_text::said(&code).is_some(), "no words for {code}");
    }
    let (ctx, mut form) = (egui::Context::default(), StatementsForm::default());
    for _ in 0..3 {
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| form.show_desktop(ctx, ui));
        });
    }
    assert_eq!(form.values.entries("clips").len(), 4, "only the clips that have a transcript");
}

fn codes(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::Object(map) => map.iter().flat_map(|(key, value)| match value.as_str() {
            Some(code) if ["text", "label", "hint", "title"].contains(&key.as_str()) => vec![code.to_string()],
            _ => codes(value),
        }).collect(),
        serde_json::Value::Array(items) => items.iter().flat_map(codes).collect(),
        _ => Vec::new(),
    }
}

fn press(form: &mut StatementsForm, code: &str, entry: Option<&str>) {
    form.desk.act(code, entry, &mut form.values);
}

#[test]
fn two_words_mark_a_statement_with_the_stops_around_and_it_needs_a_name() {
    let mut form = StatementsForm::default();
    press(&mut form, "word", Some("5"));
    assert!(form.desk.marked().is_none() && form.desk.waits_for_last());
    press(&mut form, "word", Some("2"));
    let words = form.desk.words();
    assert_eq!(form.desk.marked(), Some((words[1].to, words[6].from)), "the earlier word is IN, the stops belong to it");
    press(&mut form, "add", None);
    press(&mut form, "caption_save", None);
    assert!(form.desk.statements.is_empty() && form.values.is_on("caption_needed"), "no statement without a name");
    form.values.say("caption_name", "A");
    press(&mut form, "caption_save", None);
    assert_eq!((form.desk.statements.len(), form.desk.asks), (1, None));
    assert!(form.desk.marked().is_none(), "the marks are let go");
}

#[test]
fn a_part_goes_to_the_chosen_statement_and_a_taken_mark_follows_the_playhead() {
    let mut form = StatementsForm::default();
    for (code, entry) in [("word", "0"), ("word", "3"), ("add", "")] {
        press(&mut form, code, Some(entry));
    }
    form.values.say("caption_name", "A");
    press(&mut form, "caption_save", None);
    for (code, entry) in [("word", "8"), ("word", "10"), ("add_part", ""), ("join_smooth", "")] {
        press(&mut form, code, Some(entry));
    }
    assert_eq!(form.desk.statements[0].parts.len(), 2);
    for (code, entry) in [("word", "8"), ("word", "10"), ("marks", "out")] {
        press(&mut form, code, Some(entry));
    }
    form.values.set("playhead", Value::Share(0.9));
    press(&mut form, "playhead", None);
    assert!((form.desk.mark_out.unwrap() - 0.9 * desk::LENGTH).abs() < 0.01);
    form.values.set("playhead", Value::Share(0.0));
    press(&mut form, "playhead", None);
    let (from, to) = form.desk.marked().unwrap();
    assert!(to > from, "OUT never goes before IN");
    press(&mut form, "zoom_shut", None);
    assert_eq!(form.desk.asks, None);
    assert!(form.desk.mark_out.unwrap() < 0.9 * desk::LENGTH, "what was not saved goes back");
    press(&mut form, "statement", Some("1"));
    press(&mut form, "part", Some("1"));
    let second = form.desk.marked();
    press(&mut form, "part_up", None);
    let parts = &form.desk.statements[0].parts;
    assert_eq!((Some((parts[0].from, parts[0].to)), parts[0].joint, parts[1].joint), (second, desk::CUT, "statement.join_smooth"), "the joint stays in its place");
    press(&mut form, "part_out", None);
    assert_eq!(form.desk.statements[0].parts.len(), 1);
    form.desk.chosen = None;
    press(&mut form, "add", None);
    assert_eq!(form.desk.asks, Some(desk::Ask::Exists), "the same statement is not made twice");
    press(&mut form, "overwrite", None);
    press(&mut form, "delete", None);
    assert!(form.desk.statements.is_empty() && form.desk.chosen.is_none());
}

/// The form drawn without a window, clicked where its words stand.
struct Drawn {
    ctx: egui::Context,
    form: StatementsForm,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl Drawn {
    fn new() -> Self {
        let mut drawn = Self { ctx: egui::Context::default(), form: StatementsForm::default(), shapes: Vec::new() };
        (0..4).for_each(|_| drawn.draw(Vec::new()));
        drawn
    }

    fn draw(&mut self, events: Vec<egui::Event>) {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1720.0, 1080.0))), events, ..Default::default() };
        let form = &mut self.form;
        self.shapes = self.ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| form.show_desktop(ctx, ui));
        }).shapes;
    }

    /// Where these words were drawn last: on top when more places have them.
    fn at(&self, words: &str) -> egui::Pos2 {
        let texts = self.shapes.iter().rev().filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text().trim() == words => Some(egui::Rect::from_min_size(text.pos, text.galley.size()).center()),
            _ => None,
        });
        texts.into_iter().next().unwrap_or_else(|| panic!("'{words}' is not drawn"))
    }

    fn click(&mut self, pos: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![egui::Event::PointerMoved(pos)], vec![button(true)], vec![button(false)], Vec::new(), Vec::new()] {
            self.draw(events);
        }
    }

    fn press(&mut self, code: &str) {
        self.click(self.at(&qnc_wizard_text::text(code)));
    }
}

#[test]
fn clicks_on_the_drawn_form_make_a_statement_a_part_of_it_and_open_the_zoom() {
    let mut drawn = Drawn::new();
    let word = |drawn: &Drawn, at: usize| drawn.form.desk.words()[at].text.clone();
    let last = drawn.form.desk.words().len() - 1;
    let press_word = |drawn: &mut Drawn, at: usize| drawn.click(drawn.at(&word(drawn, at)));
    press_word(&mut drawn, 1);
    press_word(&mut drawn, 4);
    assert!(drawn.form.desk.marked().is_some());
    drawn.press("story.add_statement");
    assert_eq!(drawn.form.desk.asks, Some(desk::Ask::New));
    drawn.draw(vec![egui::Event::Text("test".into())]);
    drawn.press("common.save");
    assert_eq!((drawn.form.desk.statements.len(), drawn.form.desk.asks), (1, None));

    press_word(&mut drawn, last - 1);
    press_word(&mut drawn, last);
    drawn.press("script.add_subsegment");
    drawn.press("statement.join_smooth");
    assert_eq!(drawn.form.desk.statements[0].parts.len(), 2);

    // The card of the statement opens its first part; its IN is taken where it stands.
    let strip = drawn.at("test (2)");
    drawn.click(strip);
    assert!(drawn.form.desk.marked().is_some());
    drawn.form.desk.act("marks", Some("in"), &mut drawn.form.values);
    drawn.form.refresh();
    drawn.draw(Vec::new());
    drawn.draw(Vec::new());
    let before = drawn.form.desk.mark_in;
    drawn.form.desk.act("step_forth", None, &mut drawn.form.values);
    drawn.form.refresh();
    drawn.draw(Vec::new());
    drawn.press("common.save");
    assert!(drawn.form.desk.mark_in > before && drawn.form.desk.asks == Some(desk::Ask::Zoom), "kept, and the zoom stays open");
}
