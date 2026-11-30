//! The virtual shot table of a project database and its requests (moved unchanged
//! from the former project content store; v5 `virtual_shots`).

use crate::*;
use rusqlite::{params, Connection, OptionalExtension};
use std::time::{SystemTime, UNIX_EPOCH};

mod rows;
mod schema;
pub(crate) use rows::*;
use schema::*;

/// The tables this module owns; it writes no other.
const OWNED: [&str; 3] = ["virtual_shots", "virtual_shot_numbers", "virtual_shot_parts"];

pub(crate) struct Store {
    conn: Connection,
    schema_ready: bool,
    /// The step of Undo or Redo the last write was (the journal names it so).
    step: Option<qnc_project_journal::Step>,
}

/// What a step of Undo neither checks nor puts back: the stills of a statement (made after it
/// is saved, by the form).
const LOOSE: qnc_journal_revert::Loose<'static> = &[("virtual_shots", &["in_still_uri", "out_still_uri", "still_status", "still_error"])];

impl Store {
    /// Creates the virtual shot table if missing (read-write) and serves it; a
    /// read-only connection of a project without one reads no shots.
    pub(crate) fn attach(mut conn: Connection, access: Access) -> Result<Self> {
        if access == Access::ReadWrite {
            let tx = conn
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(err)?;
            ensure_virtual_shots_schema(&tx)?;
            tx.commit().map_err(err)?;
        }
        let schema_ready = object_exists(&conn, "table", "virtual_shots")?;
        if access == Access::ReadOnly {
            conn.pragma_update(None, "query_only", true).map_err(err)?;
        }
        qnc_db_broker::write_only_own_tables(&conn, access, &OWNED);
        Ok(Self { conn, schema_ready, step: None })
    }

    pub(crate) fn execute(&mut self, operation: &Operation) -> Result<Data> {
        self.step = None;
        if !self.schema_ready {
            return match operation {
                Operation::ListShorts | Operation::ListBroll | Operation::Undo | Operation::Redo => Ok(Data::ShortClips(Vec::new())),
                _ => Err(qnc_ui_text::text("stills.project_subclips_initialised").into()),
            };
        }
        match operation {
            Operation::SaveShort {
                project_id,
                clip_id,
                clip_name,
                in_frame,
                out_frame,
                tc_in,
                tc_out,
                caption_name,
                caption_role,
                parts,
                copied: _,
            } => self.in_one(|store| store.save_short(project_id, clip_id, clip_name, *in_frame, *out_frame, (tc_in, tc_out), (caption_name, caption_role), parts)),
            // One step back or forward, from the journal of the project (user 2026-11-30).
            Operation::Undo | Operation::Redo => self.in_one(|store| {
                store.step = step(&store.conn, matches!(operation, Operation::Undo))?;
                Ok(if store.step.is_some() { Data::Changed } else { Data::ShortClips(Vec::new()) })
            }),
            Operation::CreateCoverShot {
                project_id,
                clip_id,
                clip_name,
                in_frame,
                out_frame,
            } => self.create_cover_shot(project_id, clip_id, clip_name, (*in_frame, *out_frame)),
            Operation::ForgetCoverShot { shot_id } => self.forget_cover_shot(shot_id),
            Operation::ForgetShort { shot_id } => {
                // The statement and its parts go together or not at all.
                self.conn.execute_batch("SAVEPOINT forget_short").map_err(err)?;
                let gone = self.conn.execute("DELETE FROM virtual_shots WHERE shot_id = ?1 AND class = 'short'", [shot_id]).and_then(|_| self.conn.execute("DELETE FROM virtual_shot_parts WHERE shot_id = ?1", [shot_id]));
                if let Err(error) = gone {
                    let _ = self.conn.execute_batch("ROLLBACK TO forget_short; RELEASE forget_short");
                    return Err(err(error));
                }
                self.conn.execute_batch("RELEASE forget_short").map_err(err)?;
                Ok(Data::Changed)
            }
            Operation::ConfirmCoverShot { shot_id } => self.confirm_cover_shot(shot_id),
            Operation::ForgetUnconfirmedCoverShots { older_than_seconds } => {
                self.forget_unconfirmed_cover_shots(*older_than_seconds)
            }
            Operation::TrimShort { shot_id, in_frame, out_frame, tc_in, tc_out } => self.trim_short(shot_id, *in_frame, *out_frame, (tc_in, tc_out)),
            Operation::SetCaption { shot_id, caption_name, caption_role } => self.set_caption(shot_id, caption_name, caption_role),
            Operation::AddPart { shot_id, clip_id, in_frame, out_frame, join } => self.add_part(shot_id, clip_id, *in_frame, *out_frame, *join),
            Operation::SetParts { shot_id, parts } => self.set_parts(shot_id, parts),
            Operation::ListShorts => self.list_shorts(),
            Operation::ListBroll => self.list_b_roll(),
            Operation::MarkShortStills {
                shot_id,
                status,
                in_uri,
                out_uri,
                error,
            } => self.mark_short_stills(
                shot_id,
                status,
                in_uri.as_deref(),
                out_uri.as_deref(),
                error.as_deref(),
            ),
        }
    }

    /// `work` in one transaction: its own, or a savepoint of the one the intermediary opened.
    fn in_one(&mut self, work: impl FnOnce(&mut Self) -> Result<Data>) -> Result<Data> {
        let own = self.conn.is_autocommit();
        self.conn.execute_batch(if own { "BEGIN IMMEDIATE" } else { "SAVEPOINT shots_step" }).map_err(err)?;
        match work(self) {
            Ok(data) => {
                self.conn.execute_batch(if own { "COMMIT" } else { "RELEASE shots_step" }).map_err(err)?;
                Ok(data)
            }
            Err(error) => {
                let _ = self.conn.execute_batch(if own { "ROLLBACK" } else { "ROLLBACK TO shots_step; RELEASE shots_step" });
                Err(error)
            }
        }
    }

    fn save_short(
        &mut self,
        project_id: &str,
        clip_id: &str,
        clip_name: &str,
        in_frame: u64,
        out_frame: u64,
        (tc_in, tc_out): (&str, &str),
        (caption_name, caption_role): (&str, &str),
        parts: &[ShotPart],
    ) -> Result<Data> {
        if project_id.trim().is_empty() {
            return Err(qnc_ui_text::text("story.msg.no_active_project").into());
        }
        qnc_media_records::valid_id(clip_id).map_err(err)?;
        if out_frame <= in_frame {
            return Err(qnc_ui_text::text("story.out_after_in").into());
        }
        let project_matches: bool = self
            .conn
            .query_row(
                "SELECT count(*)=1 AND min(project_id)=?1 FROM public_project_settings",
                [project_id],
                |row| row.get(0),
            )
            .map_err(err)?;
        if !project_matches {
            return Err(qnc_ui_text::text("db.project_database_belongs_another_project").into());
        }
        require_imported_clip(&self.conn, clip_id)?;
        for part in parts {
            if part.out_frame <= part.in_frame {
                return Err(qnc_ui_text::text("story.out_after_in").into());
            }
            require_imported_clip(&self.conn, &part.clip_id)?;
        }
        // In the one transaction of `in_one`: the statement, its caption and its parts or none.
        let tx = &self.conn;
        let source_shot_id = source_row(tx, clip_id)?;
        let index = next_index(tx, clip_id, "short", "_shot_")?;
        let shot_id = format!("{clip_id}_shot_{index:03}");
        let name = format!("{} {index:03}", clip_name.trim());
        let created = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);
        tx.execute(
            "INSERT INTO virtual_shots (
                shot_id, clip_id, class, in_frame, out_frame, source_shot_id, name,
                created_at_utc, still_status, tc_in, tc_out, caption_name, caption_role
             ) VALUES (?1, ?2, 'short', ?3, ?4, ?5, ?6, ?7, 'pending', ?8, ?9, ?10, ?11)",
            params![
                shot_id,
                clip_id,
                in_frame as i64,
                out_frame as i64,
                source_shot_id,
                name,
                created,
                tc_in,
                tc_out,
                caption_name.trim(),
                caption_role.trim()
            ],
        )
        .map_err(err)?;
        for (index, part) in parts.iter().enumerate() {
            tx.execute(
                "INSERT INTO virtual_shot_parts (shot_id, part_index, clip_id, in_frame, out_frame, join_kind) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![shot_id, index as i64 + 1, part.clip_id, part.in_frame as i64, part.out_frame as i64, part.join.code()],
            )
            .map_err(err)?;
        }
        Ok(Data::SavedShort(SavedShort {
            shot_id,
            in_frame,
            out_frame,
        }))
    }

    fn list_shorts(&self) -> Result<Data> {
        if !object_exists(&self.conn, "view", "public_short_clips")? {
            return Ok(Data::ShortClips(Vec::new()));
        }
        // With the caption (user 2026-11-19), then a view made before it.
        let current_sql = [
            "SELECT shot_id, clip_id, in_frame, out_frame, name,
                in_still_uri, out_still_uri, still_status, caption_name, caption_role
            FROM public_short_clips
            ORDER BY created_at_utc, shot_id",
            "SELECT shot_id, clip_id, in_frame, out_frame, name,
                in_still_uri, out_still_uri, still_status
            FROM public_short_clips
            ORDER BY created_at_utc, shot_id",
        ];
        for sql in current_sql {
            if let Ok(mut statement) = self.conn.prepare(sql) {
                let rows: Vec<ShortClip> = statement
                    .query_map([], short_clip_row)
                    .map_err(err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(err)?;
                return Ok(Data::ShortClips(with_parts(&self.conn, rows)?));
            }
        }
        let mut statement = self
            .conn
            .prepare(
                "SELECT shot_id, clip_id, in_frame, out_frame, name
                 FROM public_short_clips
                 ORDER BY created_at_utc, shot_id",
            )
            .map_err(err)?;
        let rows = statement
            .query_map([], |row| {
                Ok(ShortClip {
                    shot_id: row.get(0)?,
                    clip_id: row.get(1)?,
                    in_frame: row.get::<_, i64>(2)?.max(0) as u64,
                    out_frame: row.get::<_, i64>(3)?.max(0) as u64,
                    name: row.get(4)?,
                    in_still_uri: None,
                    out_still_uri: None,
                    still_status: "pending".into(),
                    b_roll: false,
                    caption_name: String::new(),
                    caption_role: String::new(),
                    parts: Vec::new(),
                })
            })
            .map_err(err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(err)?;
        Ok(Data::ShortClips(rows))
    }

    /// v5 B-roll tab: the virtual shots of the covers.
    fn list_b_roll(&self) -> Result<Data> {
        if !object_exists(&self.conn, "view", "public_b_roll_clips")? {
            return Ok(Data::ShortClips(Vec::new()));
        }
        let mut statement = self
            .conn
            .prepare(
                "SELECT shot_id, clip_id, in_frame, out_frame, name,
                    in_still_uri, out_still_uri, still_status
                 FROM public_b_roll_clips
                 ORDER BY created_at_utc, shot_id",
            )
            .map_err(err)?;
        let rows = statement
            .query_map([], |row| {
                short_clip_row(row).map(|shot| ShortClip {
                    b_roll: true,
                    ..shot
                })
            })
            .map_err(err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(err)?;
        Ok(Data::ShortClips(rows))
    }

    fn mark_short_stills(
        &mut self,
        shot_id: &str,
        status: &str,
        in_uri: Option<&str>,
        out_uri: Option<&str>,
        error_message: Option<&str>,
    ) -> Result<Data> {
        if shot_id.trim().is_empty() {
            return Err(qnc_ui_text::text("story.msg.subclip_not_found").into());
        }
        if !matches!(status, "ready" | "failed" | "pending") {
            return Err("Neispravan status slicica virtualnog kadra.".into());
        }
        if let Some(uri) = in_uri {
            qnc_contracts::parse_qnc_uri(uri).map_err(err)?;
        }
        if let Some(uri) = out_uri {
            qnc_contracts::parse_qnc_uri(uri).map_err(err)?;
        }
        if error_message.is_some_and(|value| value.len() > 4096) {
            return Err("Prevelika poruka greske.".into());
        }
        let changed = self
            .conn
            .execute(
                "UPDATE virtual_shots
                 SET still_status = ?2,
                     in_still_uri = COALESCE(?3, in_still_uri),
                     out_still_uri = COALESCE(?4, out_still_uri),
                     still_error = ?5
                 WHERE shot_id = ?1 AND class IN ('short', 'b_roll')",
                params![shot_id, status, in_uri, out_uri, error_message],
            )
            .map_err(err)?;
        if changed == 0 {
            Err(qnc_ui_text::text("story.msg.subclip_not_found").into())
        } else {
            Ok(Data::Changed)
        }
    }
    /// New IN/OUT of a SubClip (class `short`): OUT after IN, both within its clip as the
    /// catalog has it; its stills are pending again (they showed the old cut).
    fn trim_short(&mut self, shot_id: &str, in_frame: u64, out_frame: u64, (tc_in, tc_out): (&str, &str)) -> Result<Data> {
        if out_frame <= in_frame {
            return Err(qnc_ui_text::text("story.out_after_in").into());
        }
        let clip_id: Option<String> = self
            .conn
            .query_row("SELECT clip_id FROM virtual_shots WHERE shot_id = ?1 AND class = 'short'", [shot_id], |row| row.get(0))
            .optional()
            .map_err(err)?;
        let clip_id = clip_id.ok_or_else(|| qnc_ui_text::text("story.msg.subclip_not_found").to_string())?;
        require_imported_clip(&self.conn, &clip_id)?;
        if let Some((frames, _)) = qnc_content_read::clip_timing_on(&self.conn, &clip_id)? {
            if frames > 0 && out_frame > frames {
                return Err(qnc_ui_text::text("story.out_after_in").into());
            }
        }
        self.conn
            .execute(
                "UPDATE virtual_shots SET in_frame = ?2, out_frame = ?3, tc_in = ?4, tc_out = ?5, still_status = 'pending', still_error = NULL
                 WHERE shot_id = ?1 AND class = 'short'",
                params![shot_id, in_frame as i64, out_frame as i64, tc_in, tc_out],
            )
            .map_err(err)?;
        Ok(Data::Changed)
    }

    fn add_part(&mut self, shot_id: &str, clip_id: &str, in_frame: u64, out_frame: u64, join: JoinKind) -> Result<Data> {
        if out_frame <= in_frame {
            return Err(qnc_ui_text::text("story.out_after_in").into());
        }
        let known: bool = self.conn.query_row("SELECT count(*) = 1 FROM virtual_shots WHERE shot_id = ?1 AND class = 'short'", [shot_id], |row| row.get(0)).map_err(err)?;
        if !known {
            return Err(qnc_ui_text::text("story.msg.subclip_not_found").into());
        }
        require_imported_clip(&self.conn, clip_id)?;
        let next: i64 = self.conn.query_row("SELECT coalesce(max(part_index), 0) + 1 FROM virtual_shot_parts WHERE shot_id = ?1", [shot_id], |row| row.get(0)).map_err(err)?;
        self.conn
            .execute("INSERT INTO virtual_shot_parts (shot_id, part_index, clip_id, in_frame, out_frame, join_kind) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![shot_id, next, clip_id, in_frame as i64, out_frame as i64, join.code()])
            .map_err(err)?;
        Ok(Data::Changed)
    }

    /// All the parts of a statement in one step: each OUT after its IN and within its imported
    /// clip; the first part is the statement's own clip and IN/OUT, its stills are made again.
    fn set_parts(&mut self, shot_id: &str, parts: &[ShotPart]) -> Result<Data> {
        let Some(first) = parts.first() else { return Err(qnc_ui_text::text("story.out_after_in").into()) };
        let known: bool = self.conn.query_row("SELECT count(*) = 1 FROM virtual_shots WHERE shot_id = ?1 AND class = 'short'", [shot_id], |row| row.get(0)).map_err(err)?;
        if !known {
            return Err(qnc_ui_text::text("story.msg.subclip_not_found").into());
        }
        for part in parts {
            if part.out_frame <= part.in_frame {
                return Err(qnc_ui_text::text("story.out_after_in").into());
            }
            require_imported_clip(&self.conn, &part.clip_id)?;
            if let Some((frames, _)) = qnc_content_read::clip_timing_on(&self.conn, &part.clip_id)? {
                if frames > 0 && part.out_frame > frames {
                    return Err(qnc_ui_text::text("story.out_after_in").into());
                }
            }
        }
        self.conn.execute_batch("SAVEPOINT set_parts").map_err(err)?;
        let written = (|| -> Result<()> {
            self.conn
                .execute(
                    "UPDATE virtual_shots SET clip_id = ?2, in_frame = ?3, out_frame = ?4, still_status = 'pending', still_error = NULL
                     WHERE shot_id = ?1 AND class = 'short'",
                    params![shot_id, first.clip_id, first.in_frame as i64, first.out_frame as i64],
                )
                .map_err(err)?;
            self.conn.execute("DELETE FROM virtual_shot_parts WHERE shot_id = ?1", [shot_id]).map_err(err)?;
            for (index, part) in parts.iter().enumerate().skip(1) {
                self.conn
                    .execute(
                        "INSERT INTO virtual_shot_parts (shot_id, part_index, clip_id, in_frame, out_frame, join_kind) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![shot_id, index as i64, part.clip_id, part.in_frame as i64, part.out_frame as i64, part.join.code()],
                    )
                    .map_err(err)?;
            }
            Ok(())
        })();
        match written {
            Ok(()) => self.conn.execute_batch("RELEASE set_parts").map_err(err)?,
            Err(error) => {
                let _ = self.conn.execute_batch("ROLLBACK TO set_parts; RELEASE set_parts");
                return Err(error);
            }
        }
        Ok(Data::Changed)
    }

    fn set_caption(&mut self, shot_id: &str, name: &str, role: &str) -> Result<Data> {
        let changed = self
            .conn
            .execute("UPDATE virtual_shots SET caption_name = ?2, caption_role = ?3 WHERE shot_id = ?1 AND class = 'short'", params![shot_id, name.trim(), role.trim()])
            .map_err(err)?;
        match changed {
            0 => Err(qnc_ui_text::text("story.msg.subclip_not_found").into()),
            _ => Ok(Data::Changed),
        }
    }

    fn confirm_cover_shot(&mut self, shot_id: &str) -> Result<Data> {
        self.conn
            .execute("UPDATE virtual_shots SET cover_pending = 0 WHERE shot_id = ?1 AND class = 'b_roll'", [shot_id])
            .map_err(err)?;
        Ok(Data::Changed)
    }

    /// The unconfirmed B-roll shots older than `older_than` seconds: confirmed when a
    /// cover of the story uses them, otherwise removed. One transaction.
    fn forget_unconfirmed_cover_shots(&mut self, older_than: u64) -> Result<Data> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let before = now.saturating_sub(older_than) as i64;
        let covers = object_exists(&self.conn, "view", "public_story_covers")?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(err)?;
        if covers {
            tx.execute(
                "UPDATE virtual_shots SET cover_pending = 0
                 WHERE class = 'b_roll' AND cover_pending = 1 AND created_at_utc < ?1
                   AND shot_id IN (SELECT virtual_shot_id FROM public_story_covers)",
                [before],
            )
            .map_err(err)?;
        }
        tx.execute(
            "DELETE FROM virtual_shots WHERE class = 'b_roll' AND cover_pending = 1 AND created_at_utc < ?1",
            [before],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(Data::Changed)
    }

    /// A B-roll shot no cover uses goes (its cover was refused); one in use stays.
    fn forget_cover_shot(&mut self, shot_id: &str) -> Result<Data> {
        let used = object_exists(&self.conn, "view", "public_story_covers")?
            && self
                .conn
                .query_row("SELECT EXISTS(SELECT 1 FROM public_story_covers WHERE virtual_shot_id = ?1)", [shot_id], |row| row.get(0))
                .map_err(err)?;
        if !used {
            self.conn
                .execute("DELETE FROM virtual_shots WHERE shot_id = ?1 AND class = 'b_roll'", [shot_id])
                .map_err(err)?;
        }
        Ok(Data::Changed)
    }

    /// v5 `add_virtual_shot_from_frames` for a cover (category `cover`): the source
    /// IN/OUT becomes a B-roll virtual shot; the Story module then puts it in a slot.
    fn create_cover_shot(
        &mut self,
        project_id: &str,
        clip_id: &str,
        clip_name: &str,
        (in_frame, out_frame): (u64, u64),
    ) -> Result<Data> {
        qnc_media_records::valid_id(clip_id).map_err(err)?;
        if out_frame <= in_frame {
            return Err(qnc_ui_text::text("story.out_after_in").into());
        }
        let project_matches: bool = self
            .conn
            .query_row(
                "SELECT count(*)=1 AND min(project_id)=?1 FROM public_project_settings",
                [project_id],
                |row| row.get(0),
            )
            .map_err(err)?;
        if !project_matches {
            return Err(qnc_ui_text::text("db.project_database_belongs_another_project").into());
        }
        require_imported_clip(&self.conn, clip_id)?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(err)?;
        let source_shot_id = source_row(&tx, clip_id)?;
        let index = next_index(&tx, clip_id, "b_roll", "_broll_")?;
        let shot_id = format!("{clip_id}_broll_{index:03}");
        let name = format!("{} B{index:03}", clip_name.trim());
        let created = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        tx.execute(
            "INSERT INTO virtual_shots (
                shot_id, clip_id, class, in_frame, out_frame, source_shot_id, name,
                created_at_utc, still_status, cover_pending
             ) VALUES (?1, ?2, 'b_roll', ?3, ?4, ?5, ?6, ?7, 'pending', 1)",
            params![
                shot_id,
                clip_id,
                in_frame as i64,
                out_frame as i64,
                source_shot_id,
                name,
                created as i64
            ],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(Data::Created(shot_id))
    }
}

impl Store {
    /// The connection the intermediary opens a leased write's transaction on.
    pub(crate) fn connection(&self) -> &Connection {
        &self.conn
    }
}

impl qnc_db_broker::OwnedTables for Store {
    const ID: &'static str = MODULE_ID;
    /// The user's edits, kept in the journal of the project (user 2026-11-25).
    const JOURNALED: &'static [&'static str] = &["virtual_shots", "virtual_shot_parts"];
    const LOOSE: qnc_journal_revert::Loose<'static> = LOOSE;
    type Operation = Operation;
    type Data = Data;
    fn is_write(operation: &Operation) -> bool {
        operation.is_write()
    }
    fn attach(connection: Connection, access: Access) -> Result<Self> {
        Store::attach(connection, access)
    }
    fn execute(&mut self, operation: &Operation) -> Result<Data> {
        Store::execute(self, operation)
    }
    fn connection(&self) -> &Connection {
        Store::connection(self)
    }
    /// What the user does to a statement is a step Undo may take back (user 2026-11-30); its
    /// stills, the shots of covers (the story's) and a statement copied from a base are not.
    fn undoable(operation: &Operation) -> bool {
        match operation {
            Operation::SaveShort { copied, .. } => !copied,
            Operation::ForgetShort { .. } | Operation::TrimShort { .. } | Operation::AddPart { .. } | Operation::SetParts { .. } | Operation::SetCaption { .. } => true,
            _ => false,
        }
    }
    fn journal_step(&mut self) -> Option<qnc_project_journal::Step> {
        self.step.take()
    }
}

/// One step back (`undo`) or forward of the statements; `None`: there is none. A statement
/// changed since by another edit refuses the step.
fn step(conn: &Connection, undo: bool) -> Result<Option<qnc_project_journal::Step>> {
    let stacks = qnc_project_journal::stacks(conn, MODULE_ID)?;
    let Some(&target) = (if undo { stacks.undo.last() } else { stacks.redo.last() }) else { return Ok(None) };
    let Some(commit) = qnc_project_journal::commit(conn, target)? else { return Ok(None) };
    if undo {
        qnc_journal_revert::revert(conn, &commit.changes, LOOSE)?;
        Ok(Some(qnc_project_journal::Step::Undo(target)))
    } else {
        qnc_journal_revert::reapply(conn, &commit.changes, LOOSE)?;
        Ok(Some(qnc_project_journal::Step::Redo(target)))
    }
}
