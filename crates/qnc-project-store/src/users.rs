//! The users of QNC in the registry (user 2026-12-26: the tables kept for it since the first QNC):
//! `users` says who they are and their role, `sessions` who signed in, when and on which computer,
//! `project_members` (in the database of a project) who works on it and in which role. What is kept
//! for the password is no part of a public view.

use rusqlite::{params, Connection, OptionalExtension};

use super::{configure_connection, init_registry_schema, now_str, ProjectStore};

/// The projects that are Ingest bases by their name: nobody works on them, workers make them.
const INGEST_BASE_PREFIX: &str = "Ingest ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRow {
    pub user_id: String,
    pub name: String,
    pub role: String,
}

fn said(error: rusqlite::Error) -> String {
    error.to_string()
}

pub(super) fn init_schema(conn: &Connection) -> Result<(), String> {
    let kept: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('users') WHERE name = 'password_json')", [], |row| row.get(0)).map_err(said)?;
    if !kept {
        // Another process may have added it since it was looked for.
        if let Err(error) = conn.execute_batch("ALTER TABLE users ADD COLUMN password_json TEXT") {
            if !error.to_string().contains("duplicate column") {
                return Err(error.to_string());
            }
        }
    }
    conn.execute_batch(
        "CREATE VIEW IF NOT EXISTS public_users AS
            SELECT user_id, display_name, role, active, created_at, updated_at FROM users;
        CREATE VIEW IF NOT EXISTS public_sessions AS
            SELECT rowid AS number, session_id, user_id, station_id, client_label, created_at, last_seen_at FROM sessions;",
    )
    .map_err(said)
}

/// Keeps that `user_id` signed in here: on this computer, under this user of its system.
fn enter(conn: &Connection, user_id: &str) -> Result<(), String> {
    let (station, label) = qnc_user_settings::place()?;
    conn.execute(
        "INSERT INTO sessions (session_id, user_id, station_id, client_label, created_at, last_seen_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![format!("ses_{}", uuid::Uuid::new_v4().simple()), user_id, station, label, now_str()],
    )
    .map_err(said)?;
    Ok(())
}

/// Keeps the user signed in as one who works on `project_id`, whose database is `conn`: the first
/// time with their role, later only when. Nobody registered yet: nothing is kept.
pub(super) fn join_project(registry: &Connection, conn: &Connection, project_id: &str, project_name: &str) -> Result<(), String> {
    if project_name.starts_with(INGEST_BASE_PREFIX) {
        return Ok(());
    }
    let id = qnc_user_settings::user_name().unwrap_or_default();
    let role: Option<String> = registry.query_row("SELECT role FROM users WHERE user_id = ?1 AND active = 1", [&id], |row| row.get(0)).optional().map_err(said)?;
    let Some(role) = role else { return Ok(()) };
    conn.execute(
        "INSERT INTO project_members (project_id, user_id, role, joined_at, last_seen_at) VALUES (?1, ?2, ?3, ?4, ?4)
         ON CONFLICT(project_id, user_id) DO UPDATE SET last_seen_at = excluded.last_seen_at",
        params![project_id, id, role, now_str()],
    )
    .map_err(said)?;
    Ok(())
}

impl ProjectStore {
    /// The users registered, the one signed in last first, those who never did by name.
    pub fn users(&self) -> Result<Vec<UserRow>, String> {
        let conn = self.open_registry()?;
        let mut statement = conn
            .prepare(
                "SELECT u.user_id, u.display_name, u.role FROM users u LEFT JOIN sessions s ON s.user_id = u.user_id
                 WHERE u.active = 1 GROUP BY u.user_id ORDER BY COALESCE(MAX(s.rowid), 0) DESC, u.display_name",
            )
            .map_err(said)?;
        let rows = statement.query_map([], |row| Ok(UserRow { user_id: row.get(0)?, name: row.get(1)?, role: row.get(2)? })).map_err(said)?;
        rows.collect::<Result<_, _>>().map_err(said)
    }

    /// What is kept for the password of `user_id`; `None`: no such user, or none kept.
    pub fn user_password(&self, user_id: &str) -> Result<Option<String>, String> {
        let kept = self.open_registry()?.query_row("SELECT password_json FROM users WHERE user_id = ?1 AND active = 1", [user_id], |row| row.get::<_, Option<String>>(0));
        Ok(kept.optional().map_err(said)?.flatten())
    }

    /// Keeps a new user and signs them in, both or neither.
    pub fn add_user(&self, user: &UserRow, password_json: &str) -> Result<(), String> {
        let mut conn = self.open_registry()?;
        init_registry_schema(&conn)?;
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(said)?;
        tx.execute(
            "INSERT INTO users (user_id, display_name, role, active, created_at, updated_at, password_json) VALUES (?1, ?2, ?3, 1, ?4, ?4, ?5)",
            params![user.user_id, user.name, user.role, now_str(), password_json],
        )
        .map_err(said)?;
        enter(&tx, &user.user_id)?;
        tx.commit().map_err(said)?;
        qnc_user_settings::changed();
        Ok(())
    }

    pub fn sign_in_user(&self, user_id: &str) -> Result<(), String> {
        enter(&self.open_registry()?, user_id)?;
        qnc_user_settings::changed();
        Ok(())
    }
}

/// The database of a project opened for its members.
pub(super) fn workspace(file: &std::path::Path) -> Result<Connection, String> {
    let conn = Connection::open(file).map_err(said)?;
    configure_connection(&conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_registry_made_before_keeps_users_and_never_shows_the_password() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE users (user_id TEXT PRIMARY KEY, display_name TEXT NOT NULL, role TEXT NOT NULL DEFAULT 'editor', active INTEGER NOT NULL DEFAULT 1, created_at TEXT, updated_at TEXT);").unwrap();
        init_registry_schema(&conn).unwrap();
        init_registry_schema(&conn).unwrap();
        conn.execute("INSERT INTO users (user_id, display_name, role, password_json) VALUES ('ana', 'Ana', 'journalist', '{}')", []).unwrap();
        assert!(conn.prepare("SELECT password_json FROM public_users").is_err());
    }

    #[test]
    fn who_opens_a_project_is_a_member_with_the_role_they_joined_in() {
        let registry = Connection::open_in_memory().unwrap();
        init_registry_schema(&registry).unwrap();
        let project = Connection::open_in_memory().unwrap();
        super::super::init_workspace_schema(&project).unwrap();
        let members = || project.prepare("SELECT user_id, role FROM public_project_members").unwrap().query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        join_project(&registry, &project, "p", "Prilog").unwrap();
        assert!(members().is_empty(), "nobody is registered");
        let me = qnc_user_settings::system_user_name().unwrap();
        registry.execute("INSERT INTO users (user_id, display_name, role) VALUES (?1, 'Ana', 'journalist')", [&me]).unwrap();
        join_project(&registry, &project, "p", "Ingest FX6").unwrap();
        assert!(members().is_empty(), "a base has no members");
        join_project(&registry, &project, "p", "Prilog").unwrap();
        registry.execute("UPDATE users SET role = 'editor'", []).unwrap();
        join_project(&registry, &project, "p", "Prilog").unwrap();
        assert_eq!(members(), [(me, "journalist".to_string())]);
    }
}
