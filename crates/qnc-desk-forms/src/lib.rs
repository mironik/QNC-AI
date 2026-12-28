//! The forms in the middle of the shared desktop (user 2026-12-26: "desktop nema smisla ako se forme
//! otvaraju izvan desktopa"). A form is asked for by the name of its program (`qnc-ai-open`), made
//! when it is first shown and kept, so what is open in it is there again. One form is worked in at a
//! time and only that one works with a player; Projects and Settings float over it as windows of their
//! own inside the desktop. A form that closes itself is let go and the one before it shows. The keys
//! belong to the form pressed last. What a form does is the form's.

mod project;
mod turn;

use std::{collections::HashMap, path::PathBuf};

use eframe::egui;
use qnc_ai_open::{Asked, How, FORMS, INGEST, MEDIA_ASSIST, PROJECTS, RESOURCES, SCRIPT, SETTINGS, STATEMENTS};
use qnc_shell_desktop_api::ShellDesktopApp;

pub const MODULE_ID: &str = "qnc.module.desk-forms";

/// The forms that float over the one worked in.
const FLOATING: [&str; 2] = [PROJECTS, SETTINGS];

type Form = Box<dyn ShellDesktopApp>;

/// The forms of the desktop of one QNC root.
pub struct DeskForms {
    root: PathBuf,
    made: HashMap<String, Form>,
    /// The forms worked in, the one shown last; each once.
    shown: Vec<String>,
    /// The floating forms open, the uppermost last.
    floats: Vec<&'static str>,
    /// The floating form that has the keys; `None`: the form worked in has them.
    active: Option<&'static str>,
    /// The look each form gives the window, its own while it is drawn.
    looks: HashMap<String, std::sync::Arc<egui::Style>>,
    /// Why the form asked for could not be shown.
    error: Option<String>,
    make: fn(&str, PathBuf) -> Result<Form, String>,
}

impl DeskForms {
    pub fn new(root: PathBuf) -> Self {
        Self { root, made: HashMap::new(), shown: Vec::new(), floats: Vec::new(), active: None, looks: HashMap::new(), error: None, make }
    }

    /// Whether the floating form of the program `name` is open.
    pub fn floats(&self, name: &str) -> bool {
        self.floats.contains(&name)
    }

    /// The program whose form is worked in.
    pub fn current(&self) -> Option<&str> {
        self.shown.last().map(String::as_str)
    }

    /// The name of the form worked in.
    pub fn title(&self) -> Option<String> {
        self.current().map(title)
    }

    /// Does what the forms and the other programs asked since the last look; the form `held` is given
    /// back to the desktop, which shows it itself.
    pub fn take_asked_but(&mut self, held: &str) -> Vec<String> {
        let mut back = Vec::new();
        for asked in qnc_ai_open::asked() {
            match asked {
                Asked::Show(name, _) if name == held => back.push(name),
                asked => self.take(asked),
            }
        }
        back
    }

    fn take(&mut self, asked: Asked) {
        match asked {
            Asked::Show(name, how) => self.show(&name, how),
            Asked::Leave => self.leave(),
        }
    }

    /// Shows the form of the program `name`.
    pub fn show(&mut self, name: &str, how: How) {
        if !FORMS.contains(&name) {
            return self.fail(name, "the desktop has no such form".into());
        }
        // How it is asked for is read by the form itself, as its own program would (its environment).
        set(qnc_ai_open::NEW_STORY, how == How::NewStory);
        if !self.made.contains_key(name) {
            set(HEADER, how == How::Header);
            let made = (self.make)(name, self.root.clone());
            set(HEADER, false);
            match made {
                Ok(form) => drop(self.made.insert(name.to_string(), form)),
                Err(error) => return self.fail(name, error),
            }
        }
        self.error = None;
        if let Some(name) = FLOATING.into_iter().find(|float| *float == name) {
            self.floats.retain(|open| *open != name);
            self.floats.push(name);
            self.active = Some(name);
            if let Some(form) = self.made.get_mut(name) {
                form.on_activated();
            }
            return log(format!("desktop shows {name}"));
        }
        // The project is chosen: its list goes.
        self.close(PROJECTS);
        self.active = None;
        if self.current() == Some(name) {
            return;
        }
        self.rest();
        self.shown.retain(|shown| shown != name);
        self.shown.push(name.to_string());
        self.wake();
        log(format!("desktop shows {name}"));
    }

    /// Closes the floating form of the program `name`.
    pub fn close(&mut self, name: &str) {
        if self.floats(name) {
            self.floats.retain(|open| *open != name);
            self.active = self.active.filter(|active| *active != name);
            if let Some(mut form) = self.made.remove(name) {
                form.on_deactivated();
            }
            log(format!("desktop closed {name}"));
        }
    }

    /// Closes the form worked in; the one before it shows again, without one the projects.
    pub fn leave(&mut self) {
        self.rest();
        if let Some(name) = self.shown.pop() {
            log(format!("desktop closed {name}"));
            self.made.remove(&name);
        }
        self.error = None;
        self.wake();
        if self.shown.is_empty() {
            self.show(PROJECTS, How::Plain);
        }
    }

    fn rest(&mut self) {
        if let Some(form) = self.shown.last().and_then(|name| self.made.get_mut(name)) {
            form.on_deactivated();
        }
    }

    fn wake(&mut self) {
        if let Some(form) = self.shown.last().and_then(|name| self.made.get_mut(name)) {
            form.on_activated();
        }
    }

    fn fail(&mut self, name: &str, error: String) {
        log(format!("desktop does not show {name}: {error}"));
        self.error = Some(qnc_wizard_text::fill("desk.not_shown", &[("form", &title(name)), ("error", &error)]));
    }

    /// The forms open as they would be asked for again: the one worked in, then the floating ones.
    pub fn open(&self) -> Vec<String> {
        self.shown.last().cloned().into_iter().chain(self.floats.iter().map(|name| name.to_string())).collect()
    }

    /// Draws the form worked in over `ui` and the floating ones over it; without `keys` the desktop
    /// itself asks something and none of them has the keyboard.
    pub fn draw(&mut self, ui: &mut egui::Ui, keys: bool) {
        if let Some(error) = &self.error {
            ui.horizontal(|ui| {
                ui.add_space(qnc_style::size("space.loose"));
                ui.label(qnc_ui_kit::words(error, qnc_desktop_theme::danger()));
            });
        }
        let (ctx, room) = (ui.ctx().clone(), ui.available_rect_before_wrap());
        self.turn(&ctx);
        if let Some(name) = self.shown.last().cloned() {
            let keys = keys && self.active.is_none();
            let left = self.with(&ctx, &name, keys, |form| {
                // Each form keeps its own places in the window's memory.
                ui.push_id(&name, |ui| form.show_in_frame(&ctx, ui, &mut qnc_board::Frame::bare()));
                form.take_navigation_request().is_some()
            });
            // The import goes on without Ingest: the story's clips open in AI Media Assist.
            if name == INGEST && left == Some(true) {
                log("ai-ingest handed over to AI Media Assist".into());
                self.leave();
                self.show(MEDIA_ASSIST, How::Plain);
                ctx.request_repaint();
            }
        }
        for name in self.floats.clone() {
            self.draw_floating(&ctx, room, name, keys);
        }
    }

    fn draw_floating(&mut self, ctx: &egui::Context, room: egui::Rect, name: &'static str, keys: bool) {
        let keys = keys && self.active == Some(name);
        let title = title(name);
        let closed = self.with(ctx, name, keys, |form| {
            let size = form.panel_size().unwrap_or(room.size() * 0.6) + qnc_float_panels::around(true);
            let place = egui::Rect::from_center_size(room.center(), size.min(room.size()));
            let panel = qnc_float_panels::Panel { key: name, title: &title, place };
            qnc_float_panels::show(ctx, room, &panel, &[], true, |ui, _| form.show_in_frame(ctx, ui, &mut qnc_board::Frame::bare())).1
        });
        if closed == Some(true) {
            self.close(name);
            ctx.request_repaint();
        }
    }
}

/// `qnc-story-header` `ASK_ENV`: the Script asks the header first.
const HEADER: &str = "QNC_STORY_HEADER";

fn set(name: &str, on: bool) {
    if on { std::env::set_var(name, "1") } else { std::env::remove_var(name) }
}

fn title(name: &str) -> String {
    qnc_wizard_text::text(&format!("desk.form.{name}"))
}

fn make(name: &str, root: PathBuf) -> Result<Form, String> {
    let factory = match name {
        PROJECTS => return project::Projects::make(root),
        SETTINGS => return project::Settings::make(root),
        RESOURCES => return Ok(Box::new(qnc_resources_form::ResourcesForm::default())),
        STATEMENTS => return Ok(Box::new(qnc_statements_form::StatementsForm::default())),
        INGEST => qnc_ingest_desktop_adapter::factory(),
        MEDIA_ASSIST => qnc_media_assist_audio_ai_desktop_adapter::factory(),
        SCRIPT => qnc_ma_script_desktop_adapter::factory(),
        "qnc-media-assist-audio" => qnc_media_assist_audio_desktop_adapter::factory(),
        "qnc-media-assist-video" => qnc_media_assist_video_desktop_adapter::factory(),
        "qnc-s-story" => qnc_s_story_desktop_adapter::factory(),
        "qnc-story" => qnc_story_desktop_adapter::factory(),
        _ => return Err("the desktop has no such form".into()),
    };
    (factory.create)(root)
}

fn log(line: String) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());

    struct Told(String);

    impl Told {
        fn say(&self, what: &str) {
            SAID.lock().unwrap().push(format!("{} {what}", self.0));
        }
    }

    impl ShellDesktopApp for Told {
        fn show_desktop(&mut self, _: &egui::Context, _: &mut egui::Ui) {}
        fn on_activated(&mut self) {
            self.say("on");
        }
        fn on_deactivated(&mut self) {
            self.say("off");
        }
    }

    impl Drop for Told {
        fn drop(&mut self) {
            self.say("gone");
        }
    }

    fn told(name: &str, _: PathBuf) -> Result<Form, String> {
        if name == "qnc-story" { Err("broken".into()) } else { Ok(Box::new(Told(name.into()))) }
    }

    #[test]
    fn one_form_is_shown_kept_for_the_return_and_let_go_when_it_closes() {
        let mut forms = DeskForms { make: told, ..DeskForms::new(std::env::temp_dir()) };
        let said = || std::mem::take(&mut *SAID.lock().unwrap());
        forms.show(SCRIPT, How::Plain);
        forms.show(MEDIA_ASSIST, How::Plain);
        assert_eq!(said(), [format!("{SCRIPT} on"), format!("{SCRIPT} off"), format!("{MEDIA_ASSIST} on")]);
        forms.show(SCRIPT, How::Plain);
        assert_eq!((forms.current(), forms.made.len(), forms.shown.len()), (Some(SCRIPT), 2, 2), "the other form waits");
        said();
        forms.leave();
        assert_eq!(said(), [format!("{SCRIPT} off"), format!("{SCRIPT} gone"), format!("{MEDIA_ASSIST} on")]);
        forms.show("qnc-story", How::Plain);
        assert!(forms.current() == Some(MEDIA_ASSIST) && forms.error.is_some(), "a form that cannot be made leaves the one shown and says why");
        forms.show(MEDIA_ASSIST, How::Plain);
        assert!(forms.error.is_none());
        said();
        forms.show(SETTINGS, How::Plain);
        forms.show(PROJECTS, How::Plain);
        assert_eq!((forms.current(), forms.active, said().len()), (Some(MEDIA_ASSIST), Some(PROJECTS), 2), "they float over the form worked in, which goes on");
        forms.show(SCRIPT, How::Plain);
        assert_eq!((forms.floats.as_slice(), forms.active), ([SETTINGS].as_slice(), None), "a project opened closes the list");
        forms.close(SETTINGS);
        (0..2).for_each(|_| forms.leave());
        assert_eq!((forms.current(), forms.floats.as_slice()), (None, [PROJECTS].as_slice()), "the desktop is never left empty");
    }

    #[test]
    fn every_form_has_its_name() {
        for name in FORMS {
            assert!(!title(name).starts_with("desk."), "{name}");
        }
    }
}
