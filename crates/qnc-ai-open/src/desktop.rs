//! The shared desktop holds the forms in its own window (user 2026-12-26: "desktop nema smisla ako
//! se forme otvaraju izvan desktopa"). Inside it a form that would open the next program, or close
//! itself, asks the desktop: a mailbox of this process. Any other program (the tray, the Wizard, a
//! form's own program) gives the desktop that runs a signal with the form's name, or starts the
//! desktop with that form. One desktop runs for one QNC root.

use std::{path::Path, sync::Mutex};

/// The program of the desktop.
pub const DESKTOP: &str = "qnc-desk";
/// The argument that says which form it opens with.
pub const SHOW: &str = "--show";
pub const PROJECTS: &str = "qnc-ai-projects";
pub const SETTINGS: &str = "qnc-ai-settings";
pub const INGEST: &str = "qnc-ingest";
pub const MEDIA_ASSIST: &str = "qnc-media-assist-audio-ai";
pub const SCRIPT: &str = "qnc-ma-script";
/// The test form of the desktop: every resource of the interface.
pub const RESOURCES: &str = "qnc-resources";
/// The form Statements made of the shared resources.
pub const STATEMENTS: &str = "qnc-statements";

/// The signal that only brings the desktop up.
pub const FRONT: &str = "front";

/// The programs whose form the desktop holds.
pub const FORMS: [&str; 11] = [PROJECTS, INGEST, MEDIA_ASSIST, SCRIPT, "qnc-media-assist-audio", "qnc-media-assist-video", "qnc-s-story", "qnc-story", SETTINGS, RESOURCES, STATEMENTS];

/// How a form is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Plain,
    /// Ingest for a new project ([`crate::NEW_STORY`]).
    NewStory,
    /// The Script that asks the story header first.
    Header,
}

/// What a form asked of the desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Show the form of this program.
    Show(String, How),
    /// Close the form shown and go back to the one before it.
    Leave,
}

struct Desktop {
    wake: Box<dyn Fn() + Send>,
    asked: Vec<Asked>,
}

static HELD: Mutex<Option<Desktop>> = Mutex::new(None);

fn held() -> std::sync::MutexGuard<'static, Option<Desktop>> {
    HELD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// This process is the desktop; `wake` has it look at what was asked.
pub fn hold(wake: impl Fn() + Send + 'static) {
    *held() = Some(Desktop { wake: Box::new(wake), asked: Vec::new() });
}

/// What was asked since the last look.
pub fn asked() -> Vec<Asked> {
    held().as_mut().map(|desktop| std::mem::take(&mut desktop.asked)).unwrap_or_default()
}

/// Closes the form shown in the desktop; `false` when this process is not the desktop and the form
/// has a window of its own.
pub fn leave() -> bool {
    ask(Asked::Leave)
}

fn ask(what: Asked) -> bool {
    let mut desktop = held();
    let Some(desktop) = desktop.as_mut() else { return false };
    desktop.asked.push(what);
    (desktop.wake)();
    true
}

/// Shows the form `name` in the desktop, wherever it is asked from.
pub(crate) fn show(root: &Path, name: &str, how: How) -> Result<std::path::PathBuf, String> {
    let program = crate::beside(DESKTOP)?;
    if ask(Asked::Show(name.into(), how)) || qnc_tray::Signal::fire(&signal(root, name)) {
        return Ok(program);
    }
    start(root, &[SHOW, name])
}

/// Starts the desktop. It follows the active project, never the one its opener works in.
fn start(root: &Path, args: &[&str]) -> Result<std::path::PathBuf, String> {
    let program = crate::beside(DESKTOP)?;
    let start = |flags: u32| {
        let mut command = std::process::Command::new(&program);
        command.current_dir(root).env("QNC_ROOT", root).env_remove(qnc_work_settings::PINNED_PROJECT_ENV).args(args);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, flags);
        #[cfg(not(windows))]
        let _ = flags;
        command.spawn()
    };
    // Outside the job of the tray, which ends its workers with itself; where the system does not let
    // it out, inside.
    start(BREAKAWAY).or_else(|_| start(0)).map(|_| program.clone()).map_err(|error| format!("{}: {error}", program.display()))
}

/// `CREATE_BREAKAWAY_FROM_JOB`.
const BREAKAWAY: u32 = 0x0100_0000;

/// Brings up the desktop as it stands, or starts it (it then opens on Ingest).
pub fn desktop(root: &Path) -> Result<(), String> {
    if qnc_tray::Signal::fire(&signal(root, FRONT)) {
        return Ok(());
    }
    start(root, &[]).map(drop)
}

/// The name one desktop of `root` keeps.
pub fn one_name(root: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut hash = std::hash::DefaultHasher::new();
    root.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase().hash(&mut hash);
    format!("QNC-AI-desktop-{:016x}", hash.finish())
}

/// The name the desktop of `root` keeps while the guest sits at it: the tray asks for it.
pub fn guest_name(root: &Path) -> String {
    format!("{}-guest", one_name(root))
}

/// The signal that asks the desktop of `root` for the form `name`.
pub fn signal(root: &Path, name: &str) -> String {
    format!("{}-{name}", one_name(root))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside_the_desktop_a_form_is_asked_for_and_nothing_is_started() {
        assert!(!leave(), "a form in its own window closes itself");
        hold(|| {});
        let root = std::env::temp_dir();
        assert!(crate::open(&root, SCRIPT).is_ok() && crate::open_for_new_story(&root, INGEST).is_ok() && leave());
        assert_eq!(asked(), [Asked::Show(SCRIPT.into(), How::Plain), Asked::Show(INGEST.into(), How::NewStory), Asked::Leave]);
        assert!(asked().is_empty(), "taken once");
        *held() = None;
    }

    #[test]
    fn a_desktop_of_another_root_has_another_name() {
        let root = std::env::temp_dir();
        assert_eq!(signal(&root, SCRIPT), signal(&root.join("."), SCRIPT));
        assert_ne!(one_name(&root), one_name(Path::new("/")));
    }
}
