//! The head of the shared desktop (user 2026-12-25: "u osnovnom je samo Novinar i Montažer, kad se
//! to nešto odabere otvaraju se njegovi izbornici"): the roles in the title bar ([`roles`]) and
//! under it the steps of the role chosen with the active project on the right ([`steps`]). Passive:
//! what is offered and what is open come from outside, a click is answered with a [`HeadIntent`].

use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use qnc_desktop_tabs::{Project, Roles, Step};
use qnc_shell_footer::Palette;

pub const MODULE_ID: &str = "qnc.module.desktop-head";

/// The height of the row of steps.
pub const STEPS_HEIGHT: f32 = 32.0;
/// The space on each side of a label.
const PAD: f32 = 12.0;

/// What was clicked in the head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadIntent {
    /// The role at this place in the contract.
    Role(usize),
    /// The step showing this application.
    Step(String),
    /// The project's name: its application.
    Project,
}

/// The roles in `rect` of the title bar.
pub fn roles(ui: &egui::Ui, rect: Rect, font: f32, palette: &Palette, roles: &Roles) -> Option<HeadIntent> {
    let mut asked = None;
    let mut left = rect.left();
    for (at, role) in roles.roles.iter().enumerate() {
        let open = roles.is_open(at);
        let (right, clicked) = item(ui, ("role", at), Pos2::new(left, rect.top()), rect.height(), font, palette, &role.label, at == roles.chosen, open);
        left = right;
        if clicked {
            asked = Some(HeadIntent::Role(at));
        }
    }
    asked
}

/// The row under the title bar: the steps of the role chosen, the project on the right. `shown` is
/// the application on screen, `open` whether a step can be opened now.
pub fn steps(ctx: &egui::Context, font: f32, palette: &Palette, roles: &Roles, project: &Project, shown: &str, open: impl Fn(&Step) -> bool) -> Option<HeadIntent> {
    let mut asked = None;
    egui::TopBottomPanel::top("qnc-desktop-steps")
        .exact_height(STEPS_HEIGHT)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(palette.surface))
        .show_separator_line(true)
        .show(ctx, |ui| {
            let bar = ui.max_rect();
            // The project first: the steps never run over its name.
            let name = project.name.as_deref().unwrap_or(qnc_ui_text::text("desktop.no_project"));
            let galley = ui.painter().layout(name.to_string(), FontId::proportional(font), palette.text, bar.width() * 0.4);
            let place = Pos2::new(bar.right() - galley.size().x - 2.0 * PAD, bar.top());
            if item(ui, ("project", 0), place, bar.height(), font, palette, name, shown == roles.project_tab, true).1 {
                asked = Some(HeadIntent::Project);
            }
            let mut left = bar.left();
            for (at, step) in roles.roles.get(roles.chosen).into_iter().flat_map(|role| role.steps.iter().enumerate()) {
                let on = step.tab.as_deref() == Some(shown);
                let (right, clicked) = item(ui, ("step", at), Pos2::new(left, bar.top()), bar.height(), font, palette, &step.label, on, open(step));
                left = right;
                if let (true, Some(tab)) = (clicked, &step.tab) {
                    asked = Some(HeadIntent::Step(tab.clone()));
                }
            }
        });
    asked
}

/// One label of the head: where it ends and whether it was clicked. A closed one is dimmed, takes no
/// click and says why under the mouse.
#[allow(clippy::too_many_arguments)]
fn item(ui: &egui::Ui, id: (&str, usize), at: Pos2, height: f32, font: f32, palette: &Palette, label: &str, on: bool, open: bool) -> (f32, bool) {
    let colour = match (on, open) {
        (true, _) => palette.text,
        (false, true) => palette.muted,
        (false, false) => palette.muted.gamma_multiply(0.45),
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(font), Color32::PLACEHOLDER);
    let rect = Rect::from_min_size(at, Vec2::new(galley.size().x + 2.0 * PAD, height));
    let response = ui.interact(rect, egui::Id::new(("qnc-desktop-head", id)), if open { Sense::click() } else { Sense::hover() });
    let hovered = open && response.hovered();
    let place = Align2::CENTER_CENTER.align_size_within_rect(galley.size(), rect).min;
    ui.painter().galley(place, galley, if hovered { palette.text } else { colour });
    if on {
        ui.painter().hline(rect.shrink2(Vec2::new(PAD, 0.0)).x_range(), rect.bottom() - 2.0, Stroke::new(2.0_f32, palette.accent));
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, open, on, label));
    let clicked = response.clicked();
    if open {
        response.on_hover_cursor(CursorIcon::PointingHand);
    } else {
        response.on_hover_text(qnc_ui_text::text("desktop.closed"));
    }
    (rect.right(), clicked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        let c = Color32::GRAY;
        Palette { bg: c, surface: c, raised: c, border: c, text: c, muted: c, accent: c, focus: c }
    }

    /// A click at `x` of the row of steps.
    fn click(x: f32, open: bool) -> Option<HeadIntent> {
        let ctx = egui::Context::default();
        let desktop = Roles::load().unwrap();
        let project = Project { name: Some("Prilog".into()), error: None };
        let mut asked = None;
        let pos = Pos2::new(x, STEPS_HEIGHT / 2.0);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![], vec![egui::Event::PointerMoved(pos)], vec![press(true)], vec![press(false)]] {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 700.0))), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                if let Some(intent) = steps(ctx, 14.0, &palette(), &desktop, &project, "ma_script", |_| open) {
                    asked = Some(intent);
                }
            });
        }
        asked
    }

    #[test]
    fn a_click_answers_with_the_step_or_the_project_and_a_closed_step_with_nothing() {
        assert_eq!(click(15.0, true), Some(HeadIntent::Step("ingest".into())));
        assert_eq!(click(15.0, false), None);
        assert_eq!(click(1185.0, false), Some(HeadIntent::Project), "the project is always open");
        assert_eq!(click(800.0, true), None);
    }
}
