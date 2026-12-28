//! A program of its own: the guest is a state of the whole program.

use eframe::egui;
use qnc_user_gate::Answer;

#[test]
fn a_click_on_the_guest_opens_the_desktop_without_a_password_and_writes_nothing() {
    let root = std::env::temp_dir().join(format!("qnc-user-gate-guest-{}", std::process::id()));
    std::fs::create_dir_all(root.join("data")).unwrap();
    let ana = qnc_users::register(&root, "Ana", "journalist", "x").unwrap();
    let (mut gate, ctx) = (qnc_user_gate::Gate::new(root.clone()), egui::Context::default());
    // Draws once with `events`; where `words` stand.
    let mut drawn = |events: Vec<egui::Event>, words: &str| {
        let mut done = None;
        let output = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| done = gate.show(ctx).or(done));
        let at = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == words => Some(text.pos + text.galley.size() / 2.0),
            _ => None,
        });
        (done, at)
    };
    let mut click = |words: &str| {
        drawn(Vec::new(), words);
        drawn(Vec::new(), words);
        let at = drawn(Vec::new(), words).1.expect(words);
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        drawn(vec![egui::Event::PointerMoved(at)], words);
        drawn(vec![press(true)], words);
        drawn(vec![press(false)], words).0
    };
    qnc_user_settings::browse();
    assert!(click(qnc_ui_text::text("common.cancel")) == Some(Answer::Left) && qnc_user_settings::browsing(), "left as it was");
    assert_eq!(click(qnc_wizard_text::text("users.guest").as_ref()), None, "chosen, not opened yet");
    assert_eq!(click(qnc_wizard_text::text("users.sign_in_do").as_ref()), Some(Answer::Guest));
    assert!(qnc_user_settings::guest() && !qnc_user_settings::browsing());
    assert_eq!(qnc_users::all(&root).unwrap(), [ana], "the guest is no user of the registry");
    let _ = std::fs::remove_dir_all(&root);
}
