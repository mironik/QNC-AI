//! The users of QNC on this computer (user 2026-12-26: "prvo ide izbor jezika, pa tek onda registracija
//! korisnika"; "Ime, uloga i lozinka... lozinka se trazi pri izboru korisnika"). They are kept in the
//! registry, in the tables the first QNC had for them (`users`, `sessions`), by the owner of the
//! registry. The password is never kept: only what is derived from it (PBKDF2-HMAC-SHA256 with a salt
//! of its own), so it cannot be read back.
//!
//! The first user registered takes over the folder of the operating system's user, and with it the
//! settings, the templates and the projects made on this computer before there were users.

use std::{num::NonZeroU32, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};

use qnc_project_store::{ProjectStore, UserRow};
use ring::{pbkdf2, rand::{SecureRandom, SystemRandom}};
use serde::{Deserialize, Serialize};

pub const MODULE_ID: &str = "qnc.module.users";

const ROUNDS: u32 = 600_000;
static KIND: pbkdf2::Algorithm = pbkdf2::PBKDF2_HMAC_SHA256;

/// The roles a user can have; the name of one is the text `users.role.<code>`.
pub const ROLES: [&str; 4] = ["journalist", "video_editor", "editor", "proofreader"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    /// The name of the user's folder: what the projects and templates know the user by.
    pub id: String,
    pub name: String,
    pub role: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    NoName,
    NoRole,
    NoPassword,
    NameTaken,
    WrongPassword,
    Failed(String),
}

#[derive(Serialize, Deserialize)]
struct Password {
    rounds: NonZeroU32,
    salt: Vec<u8>,
    derived: Vec<u8>,
}

fn folder(root: &Path) -> PathBuf {
    qnc_user_settings::computer_file(root, qnc_user_settings::USERS_FOLDER)
}

fn user(row: UserRow) -> User {
    User { id: row.user_id, name: row.name, role: row.role }
}

/// The users registered, the one signed in last first (user 2026-12-26: "zadnji korisnici na vrhu"),
/// those who never did by name. A registry that cannot be read is an error: it would look like a
/// computer with no users.
pub fn all(root: &Path) -> Result<Vec<User>, String> {
    Ok(ProjectStore::open(root)?.users()?.into_iter().map(user).collect())
}

/// The users as a form that draws asks for them, read again after a second.
fn shown(root: &Path) -> Vec<User> {
    static KNOWN: Mutex<Option<(PathBuf, Instant, Vec<User>)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, _, users)) = known.as_ref().filter(|(of, at, _)| of == root && at.elapsed() < Duration::from_secs(1)) {
        return users.clone();
    }
    let users = all(root).unwrap_or_default();
    *known = Some((root.to_path_buf(), Instant::now(), users.clone()));
    users
}

/// The name the user `id` registered with, else the id itself (a user of the operating system).
pub fn name_of(root: &Path, id: &str) -> String {
    shown(root).into_iter().find(|user| user.id.eq_ignore_ascii_case(id)).map_or_else(|| id.to_string(), |user| user.name)
}

/// The registered user signed in.
pub fn signed_in(root: &Path) -> Option<User> {
    let id = qnc_user_settings::signed_in(root).ok()??;
    shown(root).into_iter().find(|user| user.id == id)
}

/// Registers a user and signs them in.
pub fn register(root: &Path, name: &str, role: &str, password: &str) -> Result<User, Refused> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refused::NoName);
    }
    if !ROLES.contains(&role) {
        return Err(Refused::NoRole);
    }
    if password.is_empty() {
        return Err(Refused::NoPassword);
    }
    let users = all(root).map_err(Refused::Failed)?;
    if users.iter().any(|user| user.name.to_lowercase() == name.to_lowercase()) {
        return Err(Refused::NameTaken);
    }
    let id = if users.is_empty() { qnc_user_settings::system_user_name() } else { free_id(root, name, &users) }.map_err(Refused::Failed)?;
    let mut salt = vec![0; 16];
    SystemRandom::new().fill(&mut salt).map_err(|_| Refused::Failed("no random numbers".into()))?;
    let rounds = NonZeroU32::new(ROUNDS).unwrap_or(NonZeroU32::MIN);
    let mut derived = vec![0; 32];
    pbkdf2::derive(KIND, rounds, &salt, password.as_bytes(), &mut derived);
    let kept = serde_json::to_string(&Password { rounds, salt, derived }).map_err(|error| Refused::Failed(error.to_string()))?;
    let row = UserRow { user_id: id, name: name.into(), role: role.into() };
    ProjectStore::open(root).and_then(|store| store.add_user(&row, &kept)).map_err(Refused::Failed)?;
    Ok(user(row))
}

/// An id nobody has: a folder that is there holds the settings of someone else.
fn free_id(root: &Path, name: &str, users: &[User]) -> Result<String, String> {
    let (id, system) = (qnc_user_settings::folder_name(name)?, qnc_user_settings::system_user_name()?);
    let free = |id: &String| !folder(root).join(id).exists() && !id.eq_ignore_ascii_case(&system) && !users.iter().any(|user| user.id.eq_ignore_ascii_case(id));
    std::iter::once(id.clone()).chain((2..1000).map(|at| format!("{id}_{at}"))).find(free).ok_or_else(|| format!("no free folder for '{name}'"))
}

/// Signs the user `id` in with their password.
pub fn sign_in(root: &Path, id: &str, password: &str) -> Result<User, Refused> {
    let store = ProjectStore::open(root).map_err(Refused::Failed)?;
    let kept = store.user_password(id).map_err(Refused::Failed)?.ok_or(Refused::WrongPassword)?;
    let kept: Password = serde_json::from_str(&kept).map_err(|error| Refused::Failed(error.to_string()))?;
    pbkdf2::verify(KIND, kept.rounds, &kept.salt, password.as_bytes(), &kept.derived).map_err(|_| Refused::WrongPassword)?;
    store.sign_in_user(id).map_err(Refused::Failed)?;
    all(root).map_err(Refused::Failed)?.into_iter().find(|user| user.id == id).ok_or_else(|| Refused::Failed(id.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_registers_and_signs_in_only_with_the_password() {
        let root = std::env::temp_dir().join(format!("qnc-users-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        assert_eq!(all(&root), Ok(Vec::new()));
        assert_eq!(register(&root, " ", "journalist", "x"), Err(Refused::NoName));
        assert_eq!(register(&root, "Ana", "", "x"), Err(Refused::NoRole));
        assert_eq!(register(&root, "Ana", "journalist", ""), Err(Refused::NoPassword));
        let ana = register(&root, " Ana ", "journalist", "first-pass").unwrap();
        assert_eq!((ana.id.as_str(), ana.name.as_str()), (qnc_user_settings::system_user_name().unwrap().as_str(), "Ana"), "the first has what was there before");
        assert_eq!(register(&root, "ana", "editor", "x"), Err(Refused::NameTaken));
        let ivo = register(&root, "Ivo", "video_editor", "second").unwrap();
        assert_eq!((ivo.id.as_str(), signed_in(&root)), ("Ivo", Some(ivo.clone())));
        let names = || all(&root).unwrap().into_iter().map(|user| user.name).collect::<Vec<_>>();
        assert_eq!(names(), ["Ivo", "Ana"], "the last signed in is on top");
        assert_eq!(sign_in(&root, &ana.id, "second"), Err(Refused::WrongPassword));
        assert_eq!(signed_in(&root), Some(ivo), "a wrong password changes nothing");
        assert_eq!(sign_in(&root, &ana.id, "first-pass"), Ok(ana.clone()));
        assert_eq!(names(), ["Ana", "Ivo"]);
        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!((signed_in(&root), name_of(&root, &ana.id), name_of(&root, "old")), (Some(ana), "Ana".into(), "old".into()));
        for file in std::fs::read_dir(root.join("data")).unwrap().flatten().filter(|file| file.path().is_file()) {
            let bytes = std::fs::read(file.path()).unwrap();
            assert!(!bytes.windows(10).any(|part| part == b"first-pass"), "{:?} holds the password", file.path());
        }
        let registry = root.join("data/qnc-projects.db");
        for file in ["qnc-projects.db-wal", "qnc-projects.db-shm"] {
            let _ = std::fs::remove_file(root.join("data").join(file));
        }
        std::fs::write(registry, "not a database, and long enough to be read as one ".repeat(30)).unwrap();
        assert!(all(&root).is_err(), "a broken registry is not a computer with no users");
        let _ = std::fs::remove_dir_all(&root);
    }
}
