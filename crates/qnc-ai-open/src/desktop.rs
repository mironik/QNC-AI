//! The shared desktop holds the forms in its own window (user 2026-12-26): a form that would open
//! the next program, or close itself, asks the desktop instead, so nothing opens a second window
//! and nothing closes the desktop. Only a mailbox of this process: the desktop says which programs
//! it holds and takes what was asked; in a form's own window there is no desktop and nothing changes.

use std::sync::Mutex;

/// What a form asked of the desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Show the form of this program.
    Show(String),
    /// Leave the form shown.
    Back,
    /// What was asked could not be done, and why.
    Failed(String),
}

struct Desktop {
    programs: Vec<String>,
    wake: Box<dyn Fn() + Send>,
    asked: Vec<Asked>,
}

static DESKTOP: Mutex<Option<Desktop>> = Mutex::new(None);

/// This process is the shared desktop holding the forms of `programs`; `wake` has it look at what
/// was asked.
pub fn hold(programs: Vec<String>, wake: impl Fn() + Send + 'static) {
    *lock() = Some(Desktop { programs, wake: Box::new(wake), asked: Vec::new() });
}

/// What was asked since the last look.
pub fn asked() -> Vec<Asked> {
    lock().as_mut().map(|desktop| std::mem::take(&mut desktop.asked)).unwrap_or_default()
}

/// Asks the desktop to leave the form shown; `false` when the form has a window of its own.
pub fn leave() -> bool {
    ask(Asked::Back, |_| true)
}

/// Asks the desktop to show the form of `program`; `false` when no desktop here holds it.
pub(crate) fn show(program: &str) -> bool {
    ask(Asked::Show(program.to_string()), |desktop| desktop.programs.iter().any(|held| held == program))
}

pub(crate) fn failed(error: &str) {
    ask(Asked::Failed(error.to_string()), |_| true);
}

fn ask(what: Asked, holds: impl Fn(&Desktop) -> bool) -> bool {
    let mut desktop = lock();
    let Some(desktop) = desktop.as_mut().filter(|desktop| holds(desktop)) else { return false };
    desktop.asked.push(what);
    (desktop.wake)();
    true
}

fn lock() -> std::sync::MutexGuard<'static, Option<Desktop>> {
    DESKTOP.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_asks_the_desktop_only_where_there_is_one_that_holds_the_program() {
        assert!(!leave() && !show("qnc-a"), "a form in its own window");
        hold(vec!["qnc-a".into()], || {});
        assert!(show("qnc-a"));
        assert!(!show("qnc-ai-settings"), "a program the desktop does not hold opens as before");
        assert!(leave());
        assert_eq!(asked(), [Asked::Show("qnc-a".into()), Asked::Back]);
        assert!(asked().is_empty(), "taken once");
        *lock() = None;
    }
}
