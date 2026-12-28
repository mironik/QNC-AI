use super::*;

/// Every board file of the application: its rows are known, its words are in the dictionary and its
/// sizes in the style.
#[test]
fn every_board_file_is_read_and_drawn_with_its_words() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/boards");
    let mut seen = 0;
    for file in std::fs::read_dir(folder).unwrap().flatten() {
        let name = file.file_name().to_string_lossy().to_string();
        if !name.ends_with(".board.json") || name == "title-bar.board.json" {
            continue;
        }
        let text = std::fs::read_to_string(file.path()).unwrap();
        let board: Board = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
        let whole: serde_json::Value = serde_json::from_str(&text).unwrap();
        for code in codes(&whole) {
            assert!(qnc_wizard_text::said(&code).is_some(), "{name}: no words for {code}");
        }
        let mut values = Values::default();
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            if board.window.is_some() {
                board.show_window(ctx, 0.0, &mut values);
            } else {
                egui::CentralPanel::default().show(ctx, |ui| board.show_with(ui, &mut values, &mut |_, _| None));
            }
        });
        seen += 1;
    }
    assert!(seen >= 4);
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

#[test]
fn a_press_gives_the_code_of_the_file_and_a_choice_is_kept_in_the_values() {
    let board = Board::read(r#"{"board":"t","rows":[{"is":"buttons","items":[{"text":"common.save","code":"go"}]},{"if":"more","is":"check","value":"on","text":"common.cancel"}]}"#);
    let (ctx, mut values) = (egui::Context::default(), Values::default());
    let click = |values: &mut Values, words: &str| {
        let mut said = None;
        let mut frame = |values: &mut Values, events: Vec<egui::Event>| {
            let output = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| said = said.take().or(board.show(ui, values)));
            });
            output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == words => Some(text.pos + text.galley.size() / 2.0),
                _ => None,
            })
        };
        frame(values, vec![]);
        let at = frame(values, vec![])?;
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for event in [egui::Event::PointerMoved(at), press(true), press(false)] {
            frame(values, vec![event]);
        }
        said
    };
    let (save, cancel) = (words("common.save"), words("common.cancel"));
    assert_eq!(click(&mut values, &save), Some(Said { code: "go".into(), entry: None }));
    assert_eq!(click(&mut values, &cancel), None, "not shown until its value is on");
    values.turn("more", true);
    assert_eq!(click(&mut values, &cancel).map(|said| said.code), Some("on".into()));
    assert!(values.is_on("on"));
}
