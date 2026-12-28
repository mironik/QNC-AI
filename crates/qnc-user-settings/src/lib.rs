//! The settings of the user of this computer (user 2026-11-24: "racunalo moze imati vise
//! korisnika s razlicitim preferencijama"; "preset tipki je po korisniku, jezik po korisniku").
//! Each user has a folder of their own beside the computer's settings (`data/users/<user>/`). The user is
//! the one signed in to QNC (user 2026-12-26: "prvo ide izbor jezika, pa tek onda registracija
//! korisnika"; registered by `qnc-users`); until one is, who the system says it is (`USERNAME` on
//! Windows, `USER` elsewhere), never one made up. A setting is read from the user's folder,
//! and where the user has none from the computer's (`data/<file>`), so what the computer
//! chose before keeps working; a setting is always written into the user's folder.

use std::{
    path::{Path, PathBuf},
    sync::{atomic::{AtomicBool, Ordering}, Mutex},
    time::{Duration, Instant},
};

use rusqlite::{Connection, OpenFlags, OptionalExtension};

pub const MODULE_ID: &str = "qnc.module.user-settings";

/// The folder of every user's settings, beside the computer's.
pub const USERS_FOLDER: &str = "users";
/// The registry of this computer, where its owner keeps the users and their sign-ins.
const REGISTRY: &str = "qnc-projects.db";

/// Who the guest is where a user is named. No user can have it: a folder name never holds a `~`.
pub const GUEST: &str = "~guest";

/// Whether the guest sits at this program (user 2026-12-26: "korisnik Gost.. on moze samo citati").
/// It belongs to the program alone and is written nowhere: the tray and the workers go on for the
/// user who signed in last.
static GUEST_HERE: AtomicBool = AtomicBool::new(false);

/// Nobody signed in yet: the program reads as the guest does until something is to be written (user
/// 2026-12-27: "sve je slobodno dok ne zelis nesto zapisivati").
static BROWSING: AtomicBool = AtomicBool::new(false);

/// The guest was chosen: they sit at this program until it ends.
pub fn enter_as_guest() {
    BROWSING.store(false, Ordering::SeqCst);
    GUEST_HERE.store(true, Ordering::SeqCst);
}

/// Opens the program for looking, without asking who works here.
pub fn browse() {
    GUEST_HERE.store(true, Ordering::SeqCst);
    BROWSING.store(true, Ordering::SeqCst);
}

pub fn browsing() -> bool {
    BROWSING.load(Ordering::SeqCst)
}

/// A user signed in from this program: it is no longer the guest's.
pub fn leave_guest() {
    BROWSING.store(false, Ordering::SeqCst);
    GUEST_HERE.store(false, Ordering::SeqCst);
    changed();
}

pub fn guest() -> bool {
    GUEST_HERE.load(Ordering::SeqCst)
}

/// The user signed in to QNC, by the name of their folder; until one is, the user of the operating system.
pub fn user_name() -> Result<String, String> {
    let root = (!qnc_dev_diagnostics::unit_test()).then(qnc_dev_diagnostics::locate_qnc_root).flatten();
    root.map_or_else(system_user_name, |root| user_name_of(&root))
}

/// The user signed in to the QNC of `root`, else the user of the operating system. A registry that
/// cannot be read is an error: the settings of someone else are never taken for the user's.
pub fn user_name_of(root: &Path) -> Result<String, String> {
    signed_in(root)?.map_or_else(system_user_name, Ok)
}

/// What `signed_in` read last, by the root it was read for: the settings ask for the user often.
type Known = Option<(PathBuf, Instant, Option<String>)>;
static KNOWN: Mutex<Known> = Mutex::new(None);
/// How long another program's sign-in may stay unseen here.
const FRESH: Duration = Duration::from_secs(1);

/// Another user signed in from this program: who it is is read again.
pub fn changed() {
    *KNOWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
}

/// Who signed in to QNC last on this computer under this user of its system: the id of a user of the
/// registry. The registry is only read here, through its public views.
pub fn signed_in(root: &Path) -> Result<Option<String>, String> {
    if guest() {
        return Ok(Some(GUEST.to_string()));
    }
    let mut known = KNOWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, _, user)) = known.as_ref().filter(|(of, at, _)| of == root && at.elapsed() < FRESH) {
        return Ok(user.clone());
    }
    let user = read_signed_in(root)?;
    *known = Some((root.to_path_buf(), Instant::now(), user.clone()));
    Ok(user)
}

fn read_signed_in(root: &Path) -> Result<Option<String>, String> {
    let file = computer_file(root, REGISTRY);
    if !file.is_file() {
        return Ok(None);
    }
    let said = |error: rusqlite::Error| format!("{}: {error}", file.display());
    let conn = Connection::open_with_flags(&file, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(said)?;
    conn.busy_timeout(Duration::from_secs(2)).map_err(said)?;
    // A registry made before there were users has no such view until its owner opens it.
    let views: i64 = conn.query_row("SELECT count(*) FROM sqlite_master WHERE name IN ('public_users', 'public_sessions')", [], |row| row.get(0)).map_err(said)?;
    if views < 2 {
        return Ok(None);
    }
    let (station, label) = place()?;
    conn.query_row(
        "SELECT s.user_id FROM public_sessions s JOIN public_users u ON u.user_id = s.user_id
         WHERE s.station_id = ?1 AND s.client_label = ?2 AND u.active = 1 ORDER BY s.number DESC LIMIT 1",
        [station, label],
        |row| row.get(0),
    )
    .optional()
    .map_err(said)
}

/// Where a user signs in: this computer and the user of its system.
pub fn place() -> Result<(String, String), String> {
    let computer = qnc_workstation_identity::read_user_and_workstation().1.ok_or("the system names no computer")?;
    Ok((computer, system_user_name()?))
}

/// The user the operating system signed in, as a folder name. An error when the system names none.
pub fn system_user_name() -> Result<String, String> {
    let name = ["USERNAME", "USER"].iter().find_map(|key| std::env::var(key).ok().filter(|value| !value.trim().is_empty()));
    let Some(name) = name else {
        return Err("the system names no user (USERNAME / USER)".to_string());
    };
    folder_name(&name)
}

/// `name` as a folder name: letters, digits, `-`, `_`, `.` and spaces kept, anything else `_`.
pub fn folder_name(name: &str) -> Result<String, String> {
    let kept: String = name.trim().chars().map(|c| if c.is_alphanumeric() || "-_. ".contains(c) { c } else { '_' }).collect();
    let kept = kept.trim_matches(|c| c == '.' || c == ' ').to_string();
    if kept.is_empty() {
        return Err(format!("the user name '{name}' gives no folder"));
    }
    Ok(kept)
}

/// The computer's setting `file` (`data/<file>` of the QNC `root`).
pub fn computer_file(root: &Path, file: &str) -> PathBuf {
    qnc_dev_diagnostics::config_path(root).with_file_name(file)
}

/// The settings folder of the user signed in (`data/users/<user>`); it may not exist yet.
pub fn user_dir(root: &Path) -> Result<PathBuf, String> {
    Ok(computer_file(root, USERS_FOLDER).join(user_name_of(root)?))
}

/// The user's setting `file`; it may not exist yet.
pub fn user_file(root: &Path, file: &str) -> Result<PathBuf, String> {
    Ok(user_dir(root)?.join(file))
}

/// Where `file` is read from: the user's when the user has it, else the computer's when it
/// has it; `None` when neither chose.
pub fn read_from(root: &Path, file: &str) -> Option<PathBuf> {
    user_file(root, file).ok().filter(|path| path.is_file()).or_else(|| Some(computer_file(root, file)).filter(|path| path.is_file()))
}

/// Writes `text` as the user's setting `file`, the user's folder made when it is not there.
pub fn write(root: &Path, file: &str, text: &str) -> Result<(), String> {
    if guest() {
        return Err("the guest only reads".to_string());
    }
    let path = user_file(root, file)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    }
    std::fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_name_becomes_a_folder_and_none_is_an_error() {
        assert_eq!(folder_name("Miro Nikoletić").unwrap(), "Miro Nikoletić");
        assert_eq!(folder_name("dom\\miro").unwrap(), "dom_miro");
        assert!(folder_name("..").is_err());
        assert!(folder_name("  ").is_err());
    }

    #[test]
    fn the_settings_are_those_of_the_user_signed_in() {
        let root = std::env::temp_dir().join(format!("qnc-signed-in-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        let system = system_user_name().unwrap();
        assert_eq!((read_signed_in(&root), user_name_of(&root)), (Ok(None), Ok(system)));
        let conn = Connection::open(computer_file(&root, REGISTRY)).unwrap();
        assert_eq!(read_signed_in(&root), Ok(None), "a registry made before there were users");
        conn.execute_batch("CREATE TABLE public_users (user_id, active); CREATE TABLE public_sessions (number, user_id, station_id, client_label); INSERT INTO public_users VALUES ('Ana', 1), ('Ivo', 1), ('Old', 0);").unwrap();
        let (station, label) = place().unwrap();
        for (number, user, station) in [(1, "Ivo", station.as_str()), (2, "Ana", &station), (3, "Ivo", "another computer"), (4, "Old", &station)] {
            conn.execute("INSERT INTO public_sessions VALUES (?1, ?2, ?3, ?4)", rusqlite::params![number, user, station, label]).unwrap();
        }
        drop(conn);
        assert_eq!(read_signed_in(&root), Ok(Some("Ana".into())));
        std::fs::write(computer_file(&root, REGISTRY), "not a database, and long enough to be read as one ".repeat(30)).unwrap();
        assert!(read_signed_in(&root).is_err(), "never someone else in place of the user");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_user_s_setting_comes_before_the_computer_s_and_is_written_for_the_user() {
        let root = std::env::temp_dir().join(format!("qnc-user-settings-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        assert_eq!(read_from(&root, "x.json"), None);
        std::fs::write(computer_file(&root, "x.json"), "computer").unwrap();
        assert_eq!(read_from(&root, "x.json"), Some(computer_file(&root, "x.json")));
        write(&root, "x.json", "user").unwrap();
        let path = read_from(&root, "x.json").unwrap();
        assert_eq!(path, user_file(&root, "x.json").unwrap());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "user");
        let _ = std::fs::remove_dir_all(&root);
    }
}
