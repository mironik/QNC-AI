//! What the desktop asks when something is to be written and nobody is signed in (user 2026-12-27:
//! "prijava samo ako nesto hoce raditi.. sve je slobodno dok ne zelis nesto zapisivati"): the user from the
//! list, with the password; on a computer with no users the registration. Under the users always the
//! guest, who has none and only reads. It lies over the forms and can be left. The language is not
//! asked: it is the system's until the user chooses one in Settings. What it looks like are the boards
//! `contracts/boards/sign-in.board.json` and `register.board.json`; here is what their codes do; the users are
//! kept by `qnc-users`.

use std::path::PathBuf;

use eframe::egui::{self, Id};
use qnc_ui_board::{Board, Entry, Values};
use qnc_user_settings::GUEST;
use qnc_users::{Refused, User};
use qnc_wizard_text::text;

pub const MODULE_ID: &str = "qnc.module.user-gate";

const SIGN_IN: &str = include_str!("../../../contracts/boards/sign-in.board.json");
const REGISTER: &str = include_str!("../../../contracts/boards/register.board.json");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Register,
    SignIn,
}

/// How the question ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    SignedIn,
    Guest,
    /// Left as it was: nobody signed in.
    Left,
}

pub struct Gate {
    root: PathBuf,
    step: Step,
    users: Vec<User>,
    sign_in: Board,
    register: Board,
    shown: Values,
}

impl Gate {
    pub fn new(root: PathBuf) -> Self {
        let mut shown = Values::default();
        let users = qnc_users::all(&root).unwrap_or_else(|error| {
            shown.say("said", error);
            Vec::new()
        });
        // Users that cannot be read are told; nobody registers over them.
        let step = if users.is_empty() && !shown.is_on("said") { Step::Register } else { Step::SignIn };
        let mut list: Vec<Entry> = users.iter().map(|user| Entry::plain(user.id.clone(), format!("{}   {}", user.name, text(&format!("users.role.{}", user.role))))).collect();
        list.push(Entry::plain(GUEST, text("users.guest")));
        shown.list("users", list);
        shown.turn("has_users", !users.is_empty());
        let mut gate = Self { root, step, sign_in: Board::read(SIGN_IN), register: Board::read(REGISTER), shown, users };
        // The one who worked last is on top.
        if let Some(first) = gate.users.first().map(|user| user.id.clone()) {
            gate.choose(&first);
        }
        gate.shown.focus(if step == Step::Register { "name" } else { "password" });
        gate
    }

    fn choose(&mut self, user: &str) {
        self.shown.say("user", user);
        self.shown.say("password", "");
        self.shown.turn("guest", user == GUEST);
        self.shown.turn("has_password", user != GUEST);
        self.shown.focus("password");
    }

    fn go(&mut self, step: Step) {
        self.step = step;
        for name in ["said", "password", "again"] {
            self.shown.say(name, "");
        }
        if step == Step::Register {
            self.shown.say("name", "");
            self.shown.say("role", "");
        }
        self.shown.focus(if step == Step::Register { "name" } else { "password" });
    }

    /// Asks in the middle of the window, over everything in it; `None` while it is open.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Answer> {
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            return Some(Answer::Left);
        }
        let board = if self.step == Step::Register { &self.register } else { &self.sign_in };
        let said = board.show_window(ctx, 0.0, &mut self.shown);
        // The guest has no field to press Enter in.
        let guest_enters = self.step == Step::SignIn && self.shown.is_on("guest") && ctx.input(|input| input.key_pressed(egui::Key::Enter));
        let code = said.map(|said| said.code).or(guest_enters.then(|| "sign_in".to_string()))?;
        match code.as_str() {
            "cancel" => return Some(Answer::Left),
            "back" => self.go(Step::SignIn),
            "new_user" => self.go(Step::Register),
            "user" => {
                let user = self.shown.text("user").to_string();
                self.shown.say("said", "");
                self.choose(&user);
            }
            "sign_in" => return self.sign_in(),
            "register" => return self.register(),
            _ => {}
        }
        None
    }

    fn register(&mut self) -> Option<Answer> {
        if self.shown.text("password") != self.shown.text("again") {
            self.shown.say("said", text("users.passwords_differ"));
            return None;
        }
        match qnc_users::register(&self.root, self.shown.text("name"), self.shown.text("role"), self.shown.text("password")) {
            Ok(_) => self.signed_in(),
            Err(refused) => self.refuse(refused),
        }
    }

    fn sign_in(&mut self) -> Option<Answer> {
        if self.shown.is_on("guest") {
            // The guest needs no password.
            qnc_user_settings::enter_as_guest();
            self.leave();
            return Some(Answer::Guest);
        }
        match qnc_users::sign_in(&self.root, self.shown.text("user"), self.shown.text("password")) {
            Ok(_) => self.signed_in(),
            Err(refused) => {
                self.shown.say("password", "");
                self.shown.focus("password");
                self.refuse(refused)
            }
        }
    }

    fn signed_in(&mut self) -> Option<Answer> {
        qnc_user_settings::leave_guest();
        self.leave();
        Some(Answer::SignedIn)
    }

    /// The user signed in has their own language and style from here on.
    fn leave(&mut self) {
        self.shown.say("password", "");
        self.shown.say("again", "");
        if let Err(error) = qnc_ui_text::speak(&self.root, &qnc_ui_text::chosen_language(&self.root)) {
            log(&error);
        }
        qnc_style::of_user(&self.root);
    }

    fn refuse(&mut self, refused: Refused) -> Option<Answer> {
        self.shown.say("said", match refused {
            Refused::NoName => text("users.no_name"),
            Refused::NoRole => text("users.no_role"),
            Refused::NoPassword => text("users.no_password"),
            Refused::NameTaken => text("users.name_taken"),
            Refused::WrongPassword => text("users.wrong_password"),
            Refused::Failed(error) => error,
        });
        None
    }
}

/// Settings ask the desktop to choose another user.
pub fn ask_other_user(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(other_user(), true));
}

/// Whether another user was asked for since the last look.
pub fn other_user_asked(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(other_user())).unwrap_or(false)
}

fn other_user() -> Id {
    Id::new("qnc_user_gate_other")
}

fn log(line: &str) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("user-gate {line}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws the gate once with `keys` pressed.
    fn drawn(gate: &mut Gate, ctx: &egui::Context, enter: bool) -> Option<Answer> {
        let press = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        let input = egui::RawInput { events: if enter { vec![press(true), press(false)] } else { Vec::new() }, ..Default::default() };
        let mut done = None;
        let _ = ctx.run(input, |ctx| done = gate.show(ctx).or(done));
        done
    }

    #[test]
    fn registration_and_the_password_open_the_desktop() {
        let root = std::env::temp_dir().join(format!("qnc-user-gate-way-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        let (mut gate, ctx) = (Gate::new(root.clone()), egui::Context::default());
        assert_eq!(drawn(&mut gate, &ctx, false), None);
        assert_eq!(gate.step, Step::Register);
        for (name, value) in [("name", "Ana"), ("role", "journalist"), ("password", "first"), ("again", "other")] {
            gate.shown.say(name, value);
        }
        let enter_in = |gate: &mut Gate, code: &str| {
            drawn(gate, &ctx, false);
            let field = if gate.step == Step::Register { gate.register.field(code) } else { gate.sign_in.field(code) };
            ctx.memory_mut(|memory| memory.request_focus(field));
            drawn(gate, &ctx, false);
            drawn(gate, &ctx, true)
        };
        assert!(enter_in(&mut gate, "again").is_none() && gate.shown.is_on("said"), "two passwords that differ register nobody");
        gate.shown.say("again", "first");
        assert_eq!(enter_in(&mut gate, "again"), Some(Answer::SignedIn));
        assert!(gate.shown.text("password").is_empty() && gate.shown.text("again").is_empty());
        let mut gate = Gate::new(root.clone());
        gate.shown.say("password", "wrong");
        assert!(enter_in(&mut gate, "password").is_none() && gate.shown.is_on("said"));
        gate.shown.say("password", "first");
        assert_eq!(enter_in(&mut gate, "password"), Some(Answer::SignedIn));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_first_user_registers_and_later_they_are_listed() {
        let root = std::env::temp_dir().join(format!("qnc-user-gate-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        assert_eq!(Gate::new(root.clone()).step, Step::Register);
        let user = qnc_users::register(&root, "Ana", "journalist", "x").unwrap();
        let gate = Gate::new(root.clone());
        assert_eq!((gate.step, gate.shown.text("user")), (Step::SignIn, user.id.as_str()));
        for file in ["qnc-projects.db-wal", "qnc-projects.db-shm"] {
            let _ = std::fs::remove_file(root.join("data").join(file));
        }
        std::fs::write(root.join("data/qnc-projects.db"), "not a database, and long enough to be read as one ".repeat(30)).unwrap();
        let gate = Gate::new(root.clone());
        assert!(gate.step == Step::SignIn && gate.shown.is_on("said"), "nobody registers over users that cannot be read");
        let _ = std::fs::remove_dir_all(&root);
    }
}
