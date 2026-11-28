//! The journal of a project (user 2026-11-25: "a quasi git that remembers every action from the
//! start of the edit to its end, for the whole application"; "the project belongs to the user,
//! nobody but the user can delete"). One thing only: it keeps commits. A commit is one write of an
//! edit: when, who (the user and the computer), which piece wrote it and its action, and the rows
//! it changed before and after (piece `qnc-change-capture`). It only appends and reads; going
//! back to a commit is a new commit made by its owner, so nothing is ever lost here.
//!
//! The journal lives in the database the edit is written to (the project's, or a draft story's
//! of an S-Story version), in two tables of its own.

use qnc_change_capture::RowChange;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

pub const MODULE_ID: &str = "qnc.module.project-journal";

/// The tables of the journal (the writer of an edit must be let append to them).
pub const TABLES: [&str; 2] = ["project_journal", "project_journal_changes"];

pub type Result<T> = std::result::Result<T, String>;

/// A commit to append.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewCommit {
    /// Who made it: the user and the computer.
    pub author: String,
    /// The piece that wrote it (its module id).
    pub module: String,
    /// Its action (the kind of the piece's request; `undo` or `redo` for a step of undo).
    pub action: String,
    /// A step the piece's Undo may take back (a change of the user's work, not a recording).
    #[serde(default)]
    pub undoable: bool,
    /// The commit an `undo` took back or a `redo` made again.
    #[serde(default)]
    pub refers: Option<i64>,
    pub changes: Vec<RowChange>,
}

/// A step of undo a piece made: the commit it took back or made again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    Undo(i64),
    Redo(i64),
    /// The piece taken back to the moment right after a commit (user 2026-11-25: going back to a
    /// moment of the project); Undo may take it back again.
    Restore(i64),
}

impl Step {
    pub fn action(self) -> &'static str {
        match self {
            Self::Undo(_) => "undo",
            Self::Redo(_) => "redo",
            Self::Restore(_) => "restore",
        }
    }
    pub fn refers(self) -> i64 {
        match self {
            Self::Undo(id) | Self::Redo(id) | Self::Restore(id) => id,
        }
    }
    /// A going back to a moment is a step of the piece's Undo; an undo or a redo is not.
    pub fn undoable(self) -> bool {
        matches!(self, Self::Restore(_))
    }
}

/// What a piece's Undo and Redo would take: the commits Undo may take back (the newest last) and
/// the ones it took back that Redo may make again (the last taken last).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stacks {
    pub undo: Vec<i64>,
    pub redo: Vec<i64>,
}

/// A commit of the journal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    pub id: i64,
    pub made_at_utc: String,
    pub author: String,
    pub module: String,
    pub action: String,
    pub undoable: bool,
    pub refers: Option<i64>,
    pub changes: Vec<RowChange>,
}

/// The public view of the journal, as it is made.
const VIEW: &str = "CREATE VIEW public_project_journal AS SELECT id, made_at_utc, author, module, action, undoable, refers FROM project_journal";

/// Whether the journal's schema is there as [`ensure_schema`] makes it: its tables, the columns of
/// undo, its index and its view. Only reads (any connection, also one whose writes are guarded).
pub fn current(conn: &Connection) -> bool {
    let object = |kind: &str, name: &str| -> Option<String> {
        conn.query_row("SELECT sql FROM sqlite_master WHERE type = ?1 AND name = ?2", [kind, name], |row| row.get::<_, Option<String>>(0)).ok().map(Option::unwrap_or_default)
    };
    let has_undo = conn
        .query_row("SELECT count(*) FROM pragma_table_info('project_journal') WHERE name IN ('undoable', 'refers')", [], |row| row.get::<_, i64>(0))
        .is_ok_and(|count| count == 2);
    let has_row_key = conn
        .query_row("SELECT count(*) FROM pragma_table_info('project_journal_changes') WHERE name = 'row_key'", [], |row| row.get::<_, i64>(0))
        .is_ok_and(|count| count == 1);
    let squeezed = |sql: &str| sql.split_whitespace().collect::<Vec<_>>().join(" ");
    has_undo
        && has_row_key
        && object("index", "project_journal_module").is_some()
        && object("index", "project_journal_changes_row").is_some()
        && object("view", "public_project_journal").is_some_and(|sql| squeezed(&sql) == VIEW)
}

/// Creates the journal's schema when it is not there as it should be (on a connection that may
/// create tables); a journal of the first day gets the columns of undo. A schema that is there is
/// left untouched (audit S-3): no write, so no change of the schema every other connection would
/// have to notice, and no wait for the write lock. What is made is made in one transaction.
pub fn ensure_schema(conn: &Connection) -> Result<()> {
    if current(conn) {
        return Ok(());
    }
    conn.execute_batch("BEGIN IMMEDIATE").map_err(err)?;
    let made = make_schema(conn);
    let end = if made.is_ok() { "COMMIT" } else { "ROLLBACK" };
    let ended = conn.execute_batch(end).map_err(err);
    made.and(ended)
}

fn make_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS project_journal (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            made_at_utc TEXT NOT NULL,
            author TEXT NOT NULL,
            module TEXT NOT NULL,
            action TEXT NOT NULL,
            undoable INTEGER NOT NULL DEFAULT 0,
            refers INTEGER
        );
        CREATE TABLE IF NOT EXISTS project_journal_changes (
            commit_id INTEGER NOT NULL REFERENCES project_journal(id),
            seq INTEGER NOT NULL,
            tbl TEXT NOT NULL,
            op TEXT NOT NULL CHECK (op IN ('insert', 'update', 'delete')),
            before_row TEXT,
            after_row TEXT,
            row_key TEXT,
            PRIMARY KEY (commit_id, seq)
        );",
    )
    .map_err(err)?;
    // The key of the row a change changed (audit S-4): the history of one row is found by an index,
    // not by reading the JSON of every change. A journal made before gets it once, for its rows.
    let has_row_key: bool = conn
        .query_row("SELECT count(*) = 1 FROM pragma_table_info('project_journal_changes') WHERE name = 'row_key'", [], |row| row.get(0))
        .map_err(err)?;
    if !has_row_key {
        conn.execute_batch("ALTER TABLE project_journal_changes ADD COLUMN row_key TEXT;").map_err(err)?;
        let tables: Vec<String> = {
            let mut statement = conn.prepare("SELECT DISTINCT tbl FROM project_journal_changes").map_err(err)?;
            let names = statement.query_map([], |row| row.get(0)).map_err(err)?;
            names.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?
        };
        for table in tables {
            if let Some(key) = key_column(conn, &table) {
                conn.execute(
                    "UPDATE project_journal_changes SET row_key = CAST(json_extract(coalesce(after_row, before_row), ?2) AS TEXT) WHERE tbl = ?1 AND row_key IS NULL",
                    params![table, format!("$.{key}")],
                )
                .map_err(err)?;
            }
        }
    }
    conn.execute_batch("CREATE INDEX IF NOT EXISTS project_journal_changes_row ON project_journal_changes (tbl, row_key, commit_id);").map_err(err)?;
    let columns: Vec<String> = {
        let mut statement = conn.prepare("SELECT name FROM pragma_table_info('project_journal')").map_err(err)?;
        let names = statement.query_map([], |row| row.get(0)).map_err(err)?;
        names.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?
    };
    if !columns.iter().any(|column| column == "undoable") {
        conn.execute_batch("ALTER TABLE project_journal ADD COLUMN undoable INTEGER NOT NULL DEFAULT 0; ALTER TABLE project_journal ADD COLUMN refers INTEGER;").map_err(err)?;
    }
    conn.execute_batch("CREATE INDEX IF NOT EXISTS project_journal_module ON project_journal (module, id);").map_err(err)?;
    let view: Option<String> = conn.query_row("SELECT sql FROM sqlite_master WHERE type = 'view' AND name = 'public_project_journal'", [], |row| row.get(0)).ok();
    if view.as_deref().map(|sql| sql.split_whitespace().collect::<Vec<_>>().join(" ")) != Some(VIEW.to_string()) {
        conn.execute_batch(&format!("DROP VIEW IF EXISTS public_project_journal; {VIEW};")).map_err(err)?;
    }
    Ok(())
}

/// Whether the journal's tables are there.
pub fn ready(conn: &Connection) -> bool {
    conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='project_journal')", [], |row| row.get(0)).unwrap_or(false)
}

/// Appends `commit` (with no changes, nothing); its number.
pub fn append(conn: &Connection, commit: &NewCommit) -> Result<Option<i64>> {
    if commit.changes.is_empty() {
        return Ok(None);
    }
    conn.execute(
        "INSERT INTO project_journal (made_at_utc, author, module, action, undoable, refers) VALUES (strftime('%Y-%m-%dT%H:%M:%fZ','now'), ?1, ?2, ?3, ?4, ?5)",
        params![commit.author, commit.module, commit.action, commit.undoable, commit.refers],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    let text = |value: &serde_json::Value| (!value.is_null()).then(|| value.to_string());
    let mut keys: std::collections::HashMap<&str, Option<String>> = std::collections::HashMap::new();
    for (seq, change) in commit.changes.iter().enumerate() {
        let key = keys.entry(change.table.as_str()).or_insert_with(|| key_column(conn, &change.table));
        let row_key = key.as_deref().and_then(|key| key_value(change, key));
        conn.execute(
            "INSERT INTO project_journal_changes (commit_id, seq, tbl, op, before_row, after_row, row_key) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, seq as i64, change.table, change.op, text(&change.before), text(&change.after), row_key],
        )
        .map_err(err)?;
    }
    Ok(Some(id))
}

/// The column of `table`'s primary key when it is one column (a key of several columns, or none,
/// is no key of a row here).
fn key_column(conn: &Connection, table: &str) -> Option<String> {
    let mut statement = conn.prepare_cached("SELECT name FROM pragma_table_info(?1, 'main') WHERE pk > 0").ok()?;
    let names = statement.query_map([table], |row| row.get::<_, String>(0)).ok()?.collect::<rusqlite::Result<Vec<_>>>().ok()?;
    match names.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

/// The key of the row a change changed, as text (as a key is asked for): after it, else before.
fn key_value(change: &RowChange, key: &str) -> Option<String> {
    let value = change.after.get(key).filter(|value| !value.is_null()).or_else(|| change.before.get(key))?;
    match value {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Null => None,
        other => Some(other.to_string()),
    }
}

const HEAD: &str = "SELECT id, made_at_utc, author, module, action, undoable, refers FROM project_journal";

fn head(row: &rusqlite::Row<'_>) -> rusqlite::Result<Commit> {
    Ok(Commit { id: row.get(0)?, made_at_utc: row.get(1)?, author: row.get(2)?, module: row.get(3)?, action: row.get(4)?, undoable: row.get(5)?, refers: row.get(6)?, changes: Vec::new() })
}

fn parse(text: Option<String>) -> serde_json::Value {
    text.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(serde_json::Value::Null)
}

fn changes_of(conn: &Connection, id: i64) -> Result<Vec<RowChange>> {
    let mut rows = conn.prepare_cached("SELECT tbl, op, before_row, after_row FROM project_journal_changes WHERE commit_id = ?1 ORDER BY seq").map_err(err)?;
    let changes = rows
        .query_map([id], |row| Ok(RowChange { table: row.get(0)?, op: row.get(1)?, before: parse(row.get(2)?), after: parse(row.get(3)?) }))
        .map_err(err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(err)?;
    Ok(changes)
}

/// The newest `limit` commits, the newest first, with their changes.
pub fn read(conn: &Connection, limit: usize) -> Result<Vec<Commit>> {
    if !ready(conn) {
        return Ok(Vec::new());
    }
    let mut heads = conn.prepare(&format!("{HEAD} ORDER BY id DESC LIMIT ?1")).map_err(err)?;
    let mut commits = heads.query_map([limit as i64], head).map_err(err)?.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
    for commit in &mut commits {
        commit.changes = changes_of(conn, commit.id)?;
    }
    Ok(commits)
}

/// One commit with its changes (`None`: there is none of that number).
pub fn commit(conn: &Connection, id: i64) -> Result<Option<Commit>> {
    if !ready(conn) {
        return Ok(None);
    }
    let mut statement = conn.prepare(&format!("{HEAD} WHERE id = ?1")).map_err(err)?;
    let Some(mut found) = statement.query_map([id], head).map_err(err)?.next().transpose().map_err(err)? else { return Ok(None) };
    found.changes = changes_of(conn, id)?;
    Ok(Some(found))
}

/// The Undo and Redo of `module`, from its commits in their order: an undoable commit goes onto
/// Undo and empties Redo; an `undo` moves the commit it took back onto Redo; a `redo` moves it
/// back onto Undo. A commit that is neither (a recording) changes neither.
///
/// The journal only grows, so the stacks a process worked out are kept and only the commits after
/// them are read (audit S-6: every read of the story went through the whole journal of the piece).
/// A journal that is not the one they were worked out from (its last commit not there as it was)
/// is read again from its start.
pub fn stacks(conn: &Connection, module: &str) -> Result<Stacks> {
    if !ready(conn) {
        return Ok(Stacks::default());
    }
    let key = conn.path().filter(|path| !path.is_empty()).map(|path| (path.to_string(), module.to_string()));
    let known = key.as_ref().and_then(|key| stacks_known().lock().ok()?.get(key).cloned());
    let (mut last, mut stacks) = match known {
        Some((id, action, stacks)) if still_there(conn, module, id, &action) => ((id, action), stacks),
        _ => ((0, String::new()), Stacks::default()),
    };
    let mut statement = conn.prepare("SELECT id, action, undoable, refers FROM project_journal WHERE module = ?1 AND id > ?2 ORDER BY id").map_err(err)?;
    let rows = statement.query_map(params![module, last.0], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, bool>(2)?, row.get::<_, Option<i64>>(3)?))).map_err(err)?;
    for row in rows {
        let (id, action, undoable, refers) = row.map_err(err)?;
        step(&mut stacks, id, &action, undoable, refers);
        last = (id, action);
    }
    if let (Some(key), Ok(mut known)) = (key, stacks_known().lock()) {
        known.insert(key, (last.0, last.1, stacks.clone()));
    }
    Ok(stacks)
}

/// The stacks worked out in this process: by database file and piece, the last commit read (its id
/// and action) and the stacks after it.
fn stacks_known() -> &'static std::sync::Mutex<std::collections::HashMap<(String, String), (i64, String, Stacks)>> {
    static KNOWN: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<(String, String), (i64, String, Stacks)>>> = std::sync::OnceLock::new();
    KNOWN.get_or_init(Default::default)
}

/// The commit `id` of `module` is in the journal with `action` (`0`: nothing was read yet).
fn still_there(conn: &Connection, module: &str, id: i64, action: &str) -> bool {
    id == 0
        || conn
            .query_row("SELECT action = ?3 FROM project_journal WHERE id = ?1 AND module = ?2", params![id, module, action], |row| row.get(0))
            .unwrap_or(false)
}

/// One commit of a piece applied to its stacks.
fn step(stacks: &mut Stacks, id: i64, action: &str, undoable: bool, refers: Option<i64>) {
    match (action, refers) {
        ("undo", Some(target)) => {
            stacks.undo.retain(|kept| *kept != target);
            stacks.redo.push(target);
        }
        ("redo", Some(target)) => {
            stacks.redo.retain(|kept| *kept != target);
            stacks.undo.push(target);
        }
        _ if undoable => {
            stacks.undo.push(id);
            stacks.redo.clear();
        }
        _ => {}
    }
}

/// The commits of `module` after the commit `to` (all of them for `0`), the oldest first, with
/// their changes: what going back to the moment right after `to` takes back.
pub fn after(conn: &Connection, module: &str, to: i64) -> Result<Vec<Commit>> {
    if !ready(conn) {
        return Ok(Vec::new());
    }
    let mut statement = conn.prepare(&format!("{HEAD} WHERE module = ?1 AND id > ?2 ORDER BY id")).map_err(err)?;
    let mut commits = statement.query_map(params![module, to], head).map_err(err)?.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
    for commit in &mut commits {
        commit.changes = changes_of(conn, commit.id)?;
    }
    Ok(commits)
}

/// The pieces with commits after the commit `to`.
pub fn modules_after(conn: &Connection, to: i64) -> Result<Vec<String>> {
    if !ready(conn) {
        return Ok(Vec::new());
    }
    let mut statement = conn.prepare("SELECT DISTINCT module FROM project_journal WHERE id > ?1 ORDER BY module").map_err(err)?;
    let modules = statement.query_map([to], |row| row.get(0)).map_err(err)?.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
    Ok(modules)
}

/// The newest `limit` commits without their changes, the newest first, the time of each as the
/// computer reading it keeps local time (`YYYY-MM-DD HH:MM:SS`): the moments of the project.
pub fn moments(conn: &Connection, limit: usize) -> Result<Vec<Commit>> {
    if !ready(conn) {
        return Ok(Vec::new());
    }
    let mut statement = conn
        .prepare("SELECT id, COALESCE(datetime(made_at_utc, 'localtime'), made_at_utc), author, module, action, undoable, refers FROM project_journal ORDER BY id DESC LIMIT ?1")
        .map_err(err)?;
    let commits = statement.query_map([limit as i64], head).map_err(err)?.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
    Ok(commits)
}

/// The history of one row: the newest `limit` commits that changed a row of `table` whose column
/// `key` is `value` (before or after), the oldest first, each with only the changes of that row.
pub fn row_history(conn: &Connection, table: &str, key: &str, value: &str, limit: usize) -> Result<Vec<Commit>> {
    if !ready(conn) {
        return Ok(Vec::new());
    }
    if !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("not a column name: {key}"));
    }
    let path = format!("$.{key}");
    // The row asked by the table's key is found by its index (audit S-4); a change kept without a
    // key (by a program before it) and a row asked by another column are read from their JSON.
    let by_key = current(conn) && key_column(conn, table).as_deref() == Some(key);
    let (matches, matches_c) = if by_key {
        (
            "(row_key = ?3 OR (row_key IS NULL AND (json_extract(after_row, ?2) = ?3 OR json_extract(before_row, ?2) = ?3)))",
            "(c.row_key = ?3 OR (c.row_key IS NULL AND (json_extract(c.after_row, ?2) = ?3 OR json_extract(c.before_row, ?2) = ?3)))",
        )
    } else {
        ("(json_extract(after_row, ?2) = ?3 OR json_extract(before_row, ?2) = ?3)", "(json_extract(c.after_row, ?2) = ?3 OR json_extract(c.before_row, ?2) = ?3)")
    };
    let mut statement = conn
        .prepare(&format!(
            "SELECT j.id, j.made_at_utc, j.author, j.module, j.action, j.undoable, j.refers, c.op, c.before_row, c.after_row
             FROM project_journal_changes c JOIN project_journal j ON j.id = c.commit_id
             WHERE c.commit_id IN (
                 SELECT DISTINCT commit_id FROM project_journal_changes
                 WHERE tbl = ?1 AND {matches}
                 ORDER BY commit_id DESC LIMIT ?4)
               AND c.tbl = ?1 AND {matches_c}
             ORDER BY c.commit_id, c.seq"
        ))
        .map_err(err)?;
    let rows = statement
        .query_map(params![table, path, value, limit as i64], |row| {
            let head = head(row)?;
            Ok((head, RowChange { table: table.to_string(), op: row.get(7)?, before: parse(row.get(8)?), after: parse(row.get(9)?) }))
        })
        .map_err(err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(err)?;
    let mut commits: Vec<Commit> = Vec::new();
    for (head, change) in rows {
        match commits.last_mut() {
            Some(last) if last.id == head.id => last.changes.push(change),
            _ => commits.push(Commit { changes: vec![change], ..head }),
        }
    }
    Ok(commits)
}

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Audit S-3: a journal that is there is left untouched (the schema keeps its version), one
    /// made by the code before (its view written over lines) counts as there, and a journal of the
    /// first day gets what it lacks.
    #[test]
    fn a_journal_that_is_there_is_not_made_again() {
        let conn = Connection::open_in_memory().unwrap();
        assert!(!current(&conn));
        ensure_schema(&conn).unwrap();
        assert!(current(&conn));
        let version = |conn: &Connection| conn.query_row("PRAGMA schema_version", [], |row| row.get::<_, i64>(0)).unwrap();
        let made = version(&conn);
        ensure_schema(&conn).unwrap();
        assert_eq!(version(&conn), made, "nothing written");
        conn.execute_batch("DROP VIEW public_project_journal; CREATE VIEW public_project_journal AS\n            SELECT id, made_at_utc, author, module, action, undoable, refers FROM project_journal;").unwrap();
        assert!(current(&conn), "the view as the code before wrote it");
        let first_day = Connection::open_in_memory().unwrap();
        first_day.execute_batch("CREATE TABLE project_journal (id INTEGER PRIMARY KEY AUTOINCREMENT, made_at_utc TEXT NOT NULL, author TEXT NOT NULL, module TEXT NOT NULL, action TEXT NOT NULL);").unwrap();
        assert!(!current(&first_day));
        ensure_schema(&first_day).unwrap();
        assert!(current(&first_day), "the columns of undo, the changes, the index and the view made");
    }

    /// The rows an edit changed are one commit, with who and what; a write that changed nothing
    /// is no commit.
    #[test]
    fn the_rows_an_edit_changed_are_one_commit() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE t (id TEXT PRIMARY KEY, v INTEGER);").unwrap();
        ensure_schema(&conn).unwrap();
        qnc_change_capture::install(&conn, &["t"]).unwrap();
        conn.execute("INSERT INTO t VALUES ('a', 1)", []).unwrap();
        let changes = qnc_change_capture::take(&conn).unwrap();
        let commit = NewCommit { author: "miron@laptop".into(), module: "qnc.module.x".into(), action: "create".into(), undoable: true, refers: None, changes };
        assert!(append(&conn, &commit).unwrap().is_some());
        assert_eq!(append(&conn, &NewCommit { changes: Vec::new(), ..commit.clone() }).unwrap(), None);
        let read = read(&conn, 10).unwrap();
        assert_eq!(read.len(), 1);
        assert_eq!((read[0].author.as_str(), read[0].action.as_str(), read[0].changes[0].after["v"].as_i64()), ("miron@laptop", "create", Some(1)));
    }

    /// The history of one row: only the commits and changes of that row, the oldest first.
    #[test]
    fn the_history_of_one_row_is_its_commits_the_oldest_first() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE t (id TEXT PRIMARY KEY, v INTEGER);").unwrap();
        ensure_schema(&conn).unwrap();
        qnc_change_capture::install(&conn, &["t"]).unwrap();
        let commit = |sql: &str| {
            conn.execute_batch(sql).unwrap();
            let changes = qnc_change_capture::take(&conn).unwrap();
            append(&conn, &NewCommit { author: "u".into(), module: "m".into(), action: "set".into(), undoable: true, refers: None, changes }).unwrap();
        };
        commit("INSERT INTO t VALUES ('a', 1); INSERT INTO t VALUES ('b', 9);");
        commit("UPDATE t SET v = 2 WHERE id = 'a';");
        commit("UPDATE t SET v = 8 WHERE id = 'b';");
        let a = row_history(&conn, "t", "id", "a", 10).unwrap();
        assert_eq!(a.iter().map(|commit| commit.changes.iter().map(|change| change.after["v"].as_i64().unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>(), [vec![1], vec![2]]);
        assert_eq!(row_history(&conn, "t", "id", "a", 1).unwrap()[0].changes[0].after["v"], 2, "the newest ones");
        // Audit S-4: each change keeps the key of its row, and the history of a row is found by the
        // index, not by reading every change's JSON.
        let keys: Vec<String> = conn.prepare("SELECT row_key FROM project_journal_changes ORDER BY commit_id, seq").unwrap().query_map([], |row| row.get(0)).unwrap().map(|row| row.unwrap()).collect();
        assert_eq!(keys, ["a", "b", "a", "b"]);
        let plan: Vec<String> = conn
            .prepare("EXPLAIN QUERY PLAN SELECT DISTINCT commit_id FROM project_journal_changes WHERE tbl = 't' AND (row_key = 'a' OR (row_key IS NULL AND json_extract(after_row, '$.id') = 'a'))")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(3))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert!(plan.iter().any(|step| step.contains("project_journal_changes_row")), "{plan:?}");
        // A change kept without a key (by a program before) is still found, and a row asked by a
        // column that is not the table's key too.
        conn.execute("UPDATE project_journal_changes SET row_key = NULL WHERE commit_id = 2", []).unwrap();
        assert_eq!(row_history(&conn, "t", "id", "a", 10).unwrap().len(), 2);
        assert_eq!(row_history(&conn, "t", "v", "9", 10).unwrap().len(), 0, "9 is a number, asked as text");
    }

    /// A journal made before the key of a row was kept gets it once, for the rows it has.
    #[test]
    fn a_journal_made_before_gets_the_keys_of_its_rows() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE t (id TEXT PRIMARY KEY, v INTEGER);
             CREATE TABLE pair (a TEXT, b TEXT, PRIMARY KEY (a, b));
             CREATE TABLE project_journal (id INTEGER PRIMARY KEY AUTOINCREMENT, made_at_utc TEXT NOT NULL, author TEXT NOT NULL, module TEXT NOT NULL, action TEXT NOT NULL, undoable INTEGER NOT NULL DEFAULT 0, refers INTEGER);
             CREATE TABLE project_journal_changes (commit_id INTEGER NOT NULL, seq INTEGER NOT NULL, tbl TEXT NOT NULL, op TEXT NOT NULL, before_row TEXT, after_row TEXT, PRIMARY KEY (commit_id, seq));
             INSERT INTO project_journal VALUES (1, 'now', 'u', 'm', 'set', 1, NULL);
             INSERT INTO project_journal_changes VALUES (1, 0, 't', 'insert', NULL, '{\"id\":\"a\",\"v\":1}');
             INSERT INTO project_journal_changes VALUES (1, 1, 't', 'delete', '{\"id\":\"b\",\"v\":2}', NULL);
             INSERT INTO project_journal_changes VALUES (1, 2, 'pair', 'insert', NULL, '{\"a\":\"x\",\"b\":\"y\"}');",
        )
        .unwrap();
        assert!(!current(&conn));
        ensure_schema(&conn).unwrap();
        assert!(current(&conn));
        let keys: Vec<Option<String>> = conn.prepare("SELECT row_key FROM project_journal_changes ORDER BY seq").unwrap().query_map([], |row| row.get(0)).unwrap().map(|row| row.unwrap()).collect();
        assert_eq!(keys, [Some("a".to_string()), Some("b".to_string()), None], "a key of several columns is none");
        assert_eq!(row_history(&conn, "t", "id", "b", 10).unwrap()[0].changes[0].op, "delete");
    }

    /// Undo takes the newest undoable commit back onto Redo, Redo makes it again, a new edit
    /// empties Redo; a recording (not undoable) is on neither.
    #[test]
    fn undo_and_redo_follow_the_order_of_the_commits() {
        let conn = Connection::open_in_memory().unwrap();
        ensure_schema(&conn).unwrap();
        let change = vec![RowChange { table: "t".into(), op: "insert".into(), before: serde_json::Value::Null, after: serde_json::json!({ "id": 1 }) }];
        let add = |action: &str, undoable: bool, refers: Option<i64>| {
            append(&conn, &NewCommit { author: "u".into(), module: "m".into(), action: action.into(), undoable, refers, changes: change.clone() }).unwrap().unwrap()
        };
        let (a, b) = (add("edit", true, None), add("edit", true, None));
        add("record", false, None);
        assert_eq!(stacks(&conn, "m").unwrap(), Stacks { undo: vec![a, b], redo: vec![] });
        add("undo", false, Some(b));
        assert_eq!(stacks(&conn, "m").unwrap(), Stacks { undo: vec![a], redo: vec![b] });
        add("redo", false, Some(b));
        assert_eq!(stacks(&conn, "m").unwrap(), Stacks { undo: vec![a, b], redo: vec![] });
        add("undo", false, Some(b));
        let c = add("edit", true, None);
        assert_eq!(stacks(&conn, "m").unwrap(), Stacks { undo: vec![a, c], redo: vec![] }, "a new edit empties Redo");
        assert!(stacks(&conn, "other").unwrap().undo.is_empty(), "per piece");
        assert_eq!(commit(&conn, c).unwrap().unwrap().changes.len(), 1);
    }

    /// Audit S-6: on a database file the stacks are worked on from the commits after the ones read
    /// before, and they are what reading the whole journal gives; a journal made again in the same
    /// file is read from its start.
    #[test]
    fn the_stacks_read_on_from_where_they_were_are_those_of_the_whole_journal() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("project.db");
        let change = vec![RowChange { table: "t".into(), op: "insert".into(), before: serde_json::Value::Null, after: serde_json::json!({ "id": 1 }) }];
        let whole = |conn: &Connection| {
            let mut stacks = Stacks::default();
            let mut statement = conn.prepare("SELECT id, action, undoable, refers FROM project_journal WHERE module = 'm' ORDER BY id").unwrap();
            for row in statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, bool>(2)?, row.get::<_, Option<i64>>(3)?))).unwrap() {
                let (id, action, undoable, refers) = row.unwrap();
                step(&mut stacks, id, &action, undoable, refers);
            }
            stacks
        };
        {
            let conn = Connection::open(&file).unwrap();
            ensure_schema(&conn).unwrap();
            let add = |action: &str, undoable: bool, refers: Option<i64>| append(&conn, &NewCommit { author: "u".into(), module: "m".into(), action: action.into(), undoable, refers, changes: change.clone() }).unwrap().unwrap();
            let a = add("edit", true, None);
            assert_eq!(stacks(&conn, "m").unwrap(), whole(&conn));
            let b = add("edit", true, None);
            add("undo", false, Some(b));
            assert_eq!(stacks(&conn, "m").unwrap(), whole(&conn));
            add("redo", false, Some(b));
            add("undo", false, Some(a));
            assert_eq!(stacks(&conn, "m").unwrap(), whole(&conn));
            assert_eq!(stacks(&conn, "m").unwrap(), whole(&conn), "read again, nothing new");
        }
        // The same file made again: its journal starts anew and is read from its start.
        std::fs::remove_file(&file).unwrap();
        let conn = Connection::open(&file).unwrap();
        ensure_schema(&conn).unwrap();
        append(&conn, &NewCommit { author: "u".into(), module: "m".into(), action: "record".into(), undoable: false, refers: None, changes: change.clone() }).unwrap();
        assert_eq!(stacks(&conn, "m").unwrap(), Stacks::default());
        assert_eq!(stacks(&conn, "m").unwrap(), whole(&conn));
    }
}
