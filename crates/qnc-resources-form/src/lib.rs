//! The test form of the desktop (user 2026-12-27: "pokazi gotovi desktop i na njemu testnu formu koja
//! pokazuje sve resurse"): the board `contracts/boards/resources.board.json` with values that are only its
//! own. It works with no project and writes nothing.

use eframe::egui;
use qnc_shell_desktop_api::ShellDesktopApp;
use qnc_ui_board::{Board, Entry, Tone, Value, Values};
use qnc_wizard_text::text;

pub mod samples;

pub const MODULE_ID: &str = "qnc.module.resources-form";

const BOARD: &str = include_str!("../../../contracts/boards/resources.board.json");
const ASK: &str = include_str!("../../../contracts/boards/resources-ask.board.json");

pub struct ResourcesForm {
    board: Board,
    ask: Board,
    asks: bool,
    shown: Values,
    pictures: Option<samples::Pictures>,
}

impl Default for ResourcesForm {
    fn default() -> Self {
        let mut shown = Values::default();
        for name in ["nav", "side", "tab", "menu", "row"] {
            shown.say(name, "a");
        }
        for name in ["turned", "recording", "check_on", "yes"] {
            shown.turn(name, true);
        }
        shown.say("name", "QNC");
        shown.say("text", text("resources.window_words"));
        shown.set("share", Value::Share(0.57));
        let rows = [("a", "resources.first"), ("b", "resources.second"), ("c", "resources.third")];
        shown.list("rows", rows.map(|(code, words)| Entry::plain(code, text(words))).to_vec());
        let works = rows.iter().zip([30, 17, 8]).map(|((code, words), done)| Entry {
            code: code.to_string(),
            lines: vec![(Tone::Plain, text(words))],
            share: done as f32 / 30.0,
            count: format!("{done} / 30"),
            stopped: false,
            stops: done < 30,
            ..Default::default()
        });
        shown.list("works", works.collect());
        Self { board: Board::read(BOARD), ask: Board::read(ASK), asks: false, shown, pictures: None }
    }
}

impl ResourcesForm {
    fn act(&mut self, code: &str, entry: Option<&str>) {
        match code {
            "turn" => self.shown.turn("turned", !self.shown.is_on("turned")),
            "record" => self.shown.turn("recording", !self.shown.is_on("recording")),
            "ask" => self.asks = true,
            "shut" => self.asks = false,
            "tick" => {
                let mut clips = self.shown.entries("clips").to_vec();
                clips.iter_mut().filter(|clip| Some(clip.code.as_str()) == entry).for_each(|clip| clip.on = !clip.on);
                self.shown.list("clips", clips);
            }
            "marks" => {
                if let Some(Value::Marks(mut marks)) = self.shown.get("marks").cloned() {
                    marks.iter_mut().for_each(|mark| mark.taken = Some(mark.code.as_str()) == entry && !mark.taken);
                    self.shown.set("marks", Value::Marks(marks));
                }
            }
            "covers" => {
                if let Some(Value::Parts(mut parts)) = self.shown.get("covers").cloned() {
                    parts.iter_mut().for_each(|part| part.chosen = Some(part.code.as_str()) == entry);
                    self.shown.set("covers", Value::Parts(parts));
                }
            }
            "number" => {
                let number = self.shown.text("number").parse().unwrap_or(0) + entry.and_then(|step| step.parse::<i32>().ok()).unwrap_or(0);
                self.shown.say("number", number.to_string());
            }
            "folder_turn" if entry == Some("a") => {
                let open = self.shown.entries("tree").len() > 1;
                samples::tree(&mut self.shown, !open);
            }
            "name_gone" => {
                let names = self.shown.entries("names").iter().filter(|name| Some(name.code.as_str()) != entry).cloned().collect();
                self.shown.list("names", names);
            }
            "name_add" => {
                let name = self.shown.text("next").trim().to_string();
                if !name.is_empty() {
                    let mut names = self.shown.entries("names").to_vec();
                    names.push(Entry::plain(name.clone(), name));
                    self.shown.list("names", names);
                    self.shown.say("next", "");
                }
            }
            // One playhead goes over the rows of the story, one side of the zoom is in the hand.
            "row_1" => self.shown.turn("row_2", false),
            "row_2" => self.shown.turn("row_1", false),
            "zoom_in" | "zoom_player" | "zoom_out" => {
                for (name, of) in [("in_taken", "zoom_in"), ("player_on", "zoom_player"), ("out_taken", "zoom_out")] {
                    self.shown.turn(name, code == of);
                }
            }
            "play" => self.shown.turn("plays", !self.shown.is_on("plays")),
            "stop" => {
                let mut works = self.shown.entries("works").to_vec();
                for work in works.iter_mut().filter(|work| Some(work.code.as_str()) == entry) {
                    (work.stopped, work.stops) = (true, false);
                }
                self.shown.list("works", works);
            }
            _ => {}
        }
    }
}

impl ShellDesktopApp for ResourcesForm {
    fn show_desktop(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.pictures.is_none() {
            samples::values(self.pictures.insert(samples::Pictures::new(ctx)), &mut self.shown);
        }
        let place = ui.available_rect_before_wrap().shrink(qnc_style::size("space.wide"));
        let mut said = ui.allocate_new_ui(egui::UiBuilder::new().max_rect(place), |ui| egui::ScrollArea::vertical().show(ui, |ui| self.board.show(ui, &mut self.shown)).inner).inner;
        if self.asks {
            said = self.ask.show_window(ctx, 0.0, &mut self.shown).or(said);
        }
        if let Some(said) = said {
            self.act(&said.code, said.entry.as_deref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every resource is drawn with its samples, and what is pressed comes back by its code.
    #[test]
    fn the_board_draws_every_resource_and_a_mark_is_taken_and_let_go() {
        let (ctx, mut form) = (egui::Context::default(), ResourcesForm::default());
        for _ in 0..2 {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| form.show_desktop(ctx, ui));
            });
        }
        let taken = |form: &ResourcesForm| match form.shown.get("marks") {
            Some(Value::Marks(marks)) => marks.iter().filter(|mark| mark.taken).map(|mark| mark.code.clone()).collect::<Vec<_>>(),
            _ => panic!("no marks"),
        };
        assert_eq!(taken(&form), ["out"]);
        form.act("marks", Some("in"));
        assert_eq!(taken(&form), ["in"], "only one is taken");
        form.act("marks", Some("in"));
        assert!(taken(&form).is_empty());
    }
}
