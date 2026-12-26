//! What the shared desktop offers (user 2026-12-25: the title bar holds the roles, a role opens its
//! own steps; 2026-12-26: "prije toga trebali bi zajednički desktop"): the roles and the steps of
//! each from the layout contract `contracts/desktop-roles.json`, where each role stands, and the
//! active project, read again from the database. It draws nothing.
//!
//! Without an active project only the project application is open. A step whose application this
//! desktop does not have, or which has none yet, is closed.

use std::path::Path;

use serde::Deserialize;

pub const MODULE_ID: &str = "qnc.module.desktop-tabs";

const LAYOUT: &str = include_str!("../../../contracts/desktop-roles.json");

/// One step of a role: its label (in this computer's language) and the application it shows.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub label: String,
    #[serde(default)]
    pub tab: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    pub role: String,
    pub label: String,
    /// The step the role opens the first time.
    #[serde(default)]
    pub start: Option<String>,
    pub steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Layout {
    project_tab: String,
    roles: Vec<Role>,
}

/// The roles of the desktop and where each stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roles {
    pub project_tab: String,
    pub roles: Vec<Role>,
    /// The role chosen (its index).
    pub chosen: usize,
    /// The step each role was last on.
    last: Vec<Option<String>>,
}

impl Roles {
    pub fn load() -> Result<Self, String> {
        let layout = qnc_ui_text::resolve_contract(LAYOUT)?;
        Self::read(&layout.to_string())
    }

    fn read(layout: &str) -> Result<Self, String> {
        let layout: Layout = serde_json::from_str(layout).map_err(|error| format!("contracts/desktop-roles.json: {error}"))?;
        for role in &layout.roles {
            let has = |tab: &String| role.steps.iter().any(|step| step.tab.as_ref() == Some(tab));
            if role.start.as_ref().is_some_and(|start| !has(start)) {
                return Err(format!("contracts/desktop-roles.json: role {} starts on a step it does not have", role.role));
            }
        }
        if !layout.roles.iter().any(|role| role.start.is_some()) {
            return Err("contracts/desktop-roles.json: no role has a step to start on".into());
        }
        let last = layout.roles.iter().map(|role| role.start.clone()).collect();
        let chosen = layout.roles.iter().position(|role| role.start.is_some()).unwrap_or_default();
        Ok(Self { project_tab: layout.project_tab, roles: layout.roles, chosen, last })
    }

    /// Whether the role at `at` has anything to open.
    pub fn is_open(&self, at: usize) -> bool {
        self.roles.get(at).is_some_and(|role| role.start.is_some())
    }

    /// The step the chosen role stands on.
    pub fn step(&self) -> Option<&str> {
        self.last.get(self.chosen)?.as_deref()
    }

    /// Chooses a role; the step it was last on. `None` for a role with no steps yet.
    pub fn choose(&mut self, at: usize) -> Option<&str> {
        if !self.is_open(at) {
            return None;
        }
        self.chosen = at;
        self.step()
    }

    /// `tab` is shown: the chosen role stands on it; a tab only another role has chooses that role.
    /// The project application is no step and moves nothing.
    pub fn shown(&mut self, tab: &str) {
        let has = |role: &Role| role.steps.iter().any(|step| step.tab.as_deref() == Some(tab));
        let at = if self.roles.get(self.chosen).is_some_and(has) { Some(self.chosen) } else { self.roles.iter().position(has) };
        if let Some(at) = at {
            self.chosen = at;
            self.last[at] = Some(tab.to_string());
        }
    }

    /// Every application a step shows.
    pub fn tabs(&self) -> impl Iterator<Item = &str> {
        self.roles.iter().flat_map(|role| &role.steps).filter_map(|step| step.tab.as_deref())
    }
}

/// The active project as the desktop shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    /// Its name; `None` without an active project.
    pub name: Option<String>,
    /// Why it could not be read.
    pub error: Option<String>,
}

/// The active project of the database at `root`.
pub fn read(root: &Path) -> Project {
    let read = qnc_active_project_read::ActiveProjectReader::from_root(root).and_then(|reader| reader.read());
    match read {
        Ok(snapshot) => Project { name: Some(snapshot.settings.project_name), error: None },
        Err(error) if error.code == "no_active_project" => Project::default(),
        Err(error) => Project { name: None, error: Some(error.to_string()) },
    }
}

/// Reads the project again on a thread of its own, every `every` or when woken, so the
/// desktop never waits on the database (a reader waits while a background job writes
/// the project database, up to its busy timeout). It keeps only the last read, as a
/// mailbox; the database stays the truth.
pub struct Watcher {
    latest: std::sync::Arc<std::sync::Mutex<Option<Project>>>,
    wake: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Watcher {
    /// Stops the reading thread and waits for it, so nothing keeps the database open.
    fn drop(&mut self) {
        self.wake.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Watcher {
    pub fn start(root: std::path::PathBuf, every: std::time::Duration) -> Self {
        let latest = std::sync::Arc::new(std::sync::Mutex::new(None));
        let (wake, woken) = std::sync::mpsc::channel::<()>();
        let mailbox = latest.clone();
        let thread = std::thread::Builder::new().name("qnc-desktop-project".into()).spawn(move || loop {
            let project = read(&root);
            if let Ok(mut slot) = mailbox.lock() {
                *slot = Some(project);
            }
            match woken.recv_timeout(every) {
                Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        });
        Self { latest, wake: Some(wake), thread: thread.ok() }
    }

    /// The project read since the last call, if any.
    pub fn take(&self) -> Option<Project> {
        self.latest.lock().ok()?.take()
    }

    /// Read again now.
    pub fn reread(&self) {
        if let Some(wake) = &self.wake {
            let _ = wake.send(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_role_remembers_the_step_it_was_on() {
        let mut roles = Roles::load().unwrap();
        assert_eq!((roles.chosen, roles.step()), (0, Some("media_assist_audio_ai")));
        roles.shown("ma_script");
        assert_eq!(roles.choose(1), Some("storyboard"));
        assert_eq!(roles.choose(0), Some("ma_script"));
        assert_eq!(roles.choose(2), None, "a role without steps is not chosen");
        assert_eq!(roles.chosen, 0);
    }

    #[test]
    fn a_step_of_another_role_chooses_it_and_a_shared_one_stays() {
        let mut roles = Roles::load().unwrap();
        roles.shown("storyboard");
        assert_eq!(roles.chosen, 1);
        roles.shown("ingest");
        assert_eq!((roles.chosen, roles.step()), (1, Some("ingest")), "both roles have the import");
        roles.shown("project");
        assert_eq!((roles.chosen, roles.step()), (1, Some("ingest")), "the project is no step");
    }

    #[test]
    fn a_layout_with_a_start_it_does_not_have_is_an_error() {
        assert!(Roles::read(r#"{"project_tab":"p","roles":[{"role":"a","label":"l","start":"x","steps":[]}]}"#).is_err());
        assert!(Roles::read(r#"{"project_tab":"p","roles":[]}"#).is_err());
    }

    #[test]
    fn the_watcher_reads_on_its_own_thread_and_again_when_woken() {
        let root = std::env::temp_dir().join(format!("qnc_desktop_project_watch_{}", std::process::id()));
        let watcher = Watcher::start(root, std::time::Duration::from_secs(60));
        let wait = |watcher: &Watcher| {
            let start = std::time::Instant::now();
            loop {
                if let Some(project) = watcher.take() {
                    return project;
                }
                assert!(start.elapsed() < std::time::Duration::from_secs(5), "no read");
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        };
        let first = wait(&watcher);
        assert!(first.name.is_none() && first.error.is_some(), "a root without a database says why");
        assert!(watcher.take().is_none(), "a read is taken once");
        watcher.reread();
        assert!(wait(&watcher).name.is_none());
    }
}
