//! The clips of an older day left on a card (user 2026-12-27: "neki snimatelji ne brisu redovno kartice
//! pa moze zaostati neko drugo snimanje"; "ako postoje prikazes obavijest i pitanje"): which they
//! are, and which of them the base leaves out of its import while the user is asked or because the
//! user said no. Said no is not for good: the card put in again asks again.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use qnc_content_read::ClipDay;
use qnc_project_store::ProjectStore;

const TABLE: &str = "CREATE TABLE IF NOT EXISTS ingest_base_older (clip_id TEXT PRIMARY KEY, asking INTEGER NOT NULL)";

/// The clips of one older day.
#[derive(Debug, Clone, PartialEq)]
pub struct OlderDay {
    /// `2026-12-18`.
    pub day: String,
    pub clips: Vec<String>,
    pub seconds: f64,
}

/// The clips left out of the import, and whether the user is still being asked about them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Held {
    pub clips: BTreeSet<String>,
    pub asking: bool,
}

/// The waiting clips shot before the latest day on the card, day by day, the newest first. A clip
/// without a day is not older: nothing is known of it.
fn older_of(clips: &[ClipDay], not_taken: &BTreeSet<String>) -> Vec<OlderDay> {
    let Some(latest) = clips.iter().filter_map(|clip| clip.day.as_deref()).max() else { return Vec::new() };
    let mut days: BTreeMap<&str, OlderDay> = BTreeMap::new();
    for clip in clips.iter().filter(|clip| clip.waits && !not_taken.contains(&clip.clip_id)) {
        let Some(day) = clip.day.as_deref().filter(|day| *day < latest) else { continue };
        let of = days.entry(day).or_insert_with(|| OlderDay { day: day.into(), clips: Vec::new(), seconds: 0.0 });
        of.clips.push(clip.clip_id.clone());
        of.seconds += clip.seconds;
    }
    days.into_values().rev().collect()
}

/// The clips of older days in the base Ingest works in now that are not imported, here or in a base
/// it links to.
pub fn older(root: &Path) -> Result<Vec<OlderDay>, String> {
    let store = ProjectStore::open(root)?;
    let Some(active) = store.list_projects()?.into_iter().find(|row| super::working(row)) else { return Ok(Vec::new()) };
    let (file, _) = store.project_db_binding(&active.project_id)?;
    Ok(older_of(&qnc_content_read::clip_days_of_file(&file)?, &super::had_elsewhere(&store, &active.project_id)?))
}

/// Leaves `clips` out of the import of the base Ingest works in now, in place of those left out before.
pub fn hold(root: &Path, clips: &[String], asking: bool) -> Result<(), String> {
    let store = ProjectStore::open(root)?;
    let active = store.list_projects()?.into_iter().find(|row| super::working(row)).ok_or("no active Ingest base")?;
    let (file, _) = store.project_db_binding(&active.project_id)?;
    let mut conn = super::writable(&file)?;
    conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(|error| error.to_string())?;
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(|error| error.to_string())?;
    tx.execute_batch(TABLE).map_err(|error| error.to_string())?;
    tx.execute("DELETE FROM ingest_base_older", []).map_err(|error| error.to_string())?;
    for clip in clips {
        tx.execute("INSERT INTO ingest_base_older (clip_id, asking) VALUES (?1, ?2)", rusqlite::params![clip, asking]).map_err(|error| error.to_string())?;
    }
    tx.commit().map_err(|error| error.to_string())
}

/// What the base `id` leaves out (nothing in a base that was never asked about).
pub fn held(root: &Path, id: &str) -> Result<Held, String> {
    held_in(&ProjectStore::open(root)?, id)
}

pub(crate) fn held_in(store: &ProjectStore, id: &str) -> Result<Held, String> {
    let (file, _) = store.project_db_binding(id)?;
    let conn = rusqlite::Connection::open_with_flags(&file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|error| error.to_string())?;
    conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(|error| error.to_string())?;
    let there: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name = 'ingest_base_older')", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let mut held = Held::default();
    if there {
        let mut statement = conn.prepare("SELECT clip_id, asking FROM ingest_base_older").map_err(|error| error.to_string())?;
        for row in statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))).map_err(|error| error.to_string())? {
            let (clip, asking) = row.map_err(|error| error.to_string())?;
            held.asking |= asking;
            held.clips.insert(clip);
        }
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(id: &str, day: Option<&str>, waits: bool) -> ClipDay {
        ClipDay { clip_id: id.into(), day: day.map(str::to_string), seconds: 10.0, waits }
    }

    #[test]
    fn only_waiting_clips_of_an_earlier_day_are_older() {
        let clips = [
            clip("new", Some("2026-12-26"), true),
            clip("old", Some("2026-12-18"), true),
            clip("old2", Some("2026-12-18"), true),
            clip("oldest", Some("2026-11-30"), true),
            clip("imported", Some("2026-12-18"), false),
            clip("elsewhere", Some("2026-12-18"), true),
            clip("no_day", None, true),
        ];
        let found = older_of(&clips, &["elsewhere".to_string()].into());
        assert_eq!(found.iter().map(|day| (day.day.as_str(), day.clips.len())).collect::<Vec<_>>(), [("2026-12-18", 2), ("2026-11-30", 1)]);
        assert_eq!(found[0].seconds, 20.0);
        assert!(older_of(&clips[..1], &Default::default()).is_empty(), "a card of one day asks nothing");
        // The newest day imported already: what is left of the older one is still asked about.
        assert_eq!(older_of(&[clip("new", Some("2026-12-26"), false), clip("old", Some("2026-12-18"), true)], &Default::default()).len(), 1);
    }
}
