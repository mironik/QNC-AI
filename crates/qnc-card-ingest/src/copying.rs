//! How far the copy of a card is, in bytes, and the clip copied now (user 2026-12-25: a clip of
//! 30 GB is copied for over a minute and the window said "0 / 37" all that time). Read only: the
//! size of a clip is that of its file on the card, asked once; what is copied is the size of the
//! copy the worker writes. Nothing is told when nothing is copied (the media stay linked) or a
//! size is not known.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use qnc_ingest_import_worker::{copy_of_original, ConfigMediaOpener, MediaOpener};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Copying {
    /// The clip copied now; empty between two clips.
    pub clip: String,
    /// It is copied whole and read back to be verified.
    pub checking: bool,
    pub done_bytes: u64,
    pub total_bytes: u64,
}

/// One clip of the import.
struct Item {
    name: String,
    bytes: u64,
    imported: bool,
    /// How much of its copy is written, when it is the clip copied now.
    writing: Option<u64>,
}

/// The copy of `items` as a whole; `None` once every one is imported.
fn sum(items: &[Item]) -> Option<Copying> {
    if items.iter().all(|item| item.imported) {
        return None;
    }
    let mut copying = Copying { total_bytes: items.iter().map(|item| item.bytes).sum(), ..Default::default() };
    for item in items {
        match item.writing {
            _ if item.imported => copying.done_bytes += item.bytes,
            Some(written) => {
                copying.done_bytes += written.min(item.bytes);
                copying.clip = item.name.clone();
                copying.checking = item.bytes > 0 && written >= item.bytes;
            }
            None => {}
        }
    }
    (copying.total_bytes > 0).then_some(copying)
}

/// The copy into the base this program works in, read once a second on a thread of its own while
/// somebody takes it.
pub(crate) fn watch(root: &Path) -> Receiver<Option<Copying>> {
    let (send, read) = channel();
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        let opener = ConfigMediaOpener::of_root(&root, std::sync::Arc::new(|| false));
        let mut sizes = HashMap::new();
        let mut said = String::new();
        loop {
            let now = now(&root, &opener, &mut sizes).unwrap_or_else(|error| {
                if error != said {
                    crate::log(format!("ai-card-ingest copy not read: {error}"));
                    said = error;
                }
                None
            });
            if send.send(now).is_err() {
                return;
            }
            std::thread::sleep(crate::READ);
        }
    });
    read
}

fn now(root: &PathBuf, opener: &dyn MediaOpener, sizes: &mut HashMap<String, u64>) -> Result<Option<Copying>, String> {
    let active = qnc_active_project_read::ActiveProjectReader::from_root(root).map_err(|error| error.to_string())?;
    let settings = active.read().map_err(|error| error.to_string())?.settings;
    let content = qnc_content_read::ContentReader::for_project(active.settings_reader(), &settings)?;
    let plan = qnc_ingest_work_plan::IngestWorkPlan::from_settings(settings)?;
    if plan.media != qnc_ingest_work_plan::IngestMedia::Original {
        return Ok(None);
    }
    let folder = content.database_file().parent().ok_or("the base has no folder")?.to_path_buf();
    let not_taken = qnc_ingest_base::not_taken(root)?;
    let clips: HashMap<_, _> = content.summaries()?.into_iter().map(|clip| (clip.clip_id.clone(), clip)).collect();
    let mut items = Vec::new();
    for original in qnc_content_read::clip_originals_of_file(content.database_file())? {
        // A clip whose import failed is told apart by the window; it is not waited for here.
        let Some(clip) = clips.get(&original.clip_id).filter(|clip| !not_taken.contains(&clip.clip_id) && clip.import_status != "failed") else { continue };
        let bytes = match sizes.get(&clip.clip_id) {
            Some(bytes) => *bytes,
            None => {
                let size = |path: PathBuf| std::fs::metadata(path).ok().map(|file| file.len());
                // The card may be out already: an imported clip is as long as its copy.
                let copy = || original.imported.then(|| size(copy_of_original(&folder, &clip.clip_id, &original.original_uri))).flatten();
                let Some(bytes) = opener.local_path(&original.original_uri).and_then(size).or_else(copy) else { return Ok(None) };
                sizes.insert(clip.clip_id.clone(), bytes);
                bytes
            }
        };
        let writing = (clip.import_status == "processing").then(|| std::fs::metadata(copy_of_original(&folder, &clip.clip_id, &original.original_uri)).map_or(0, |file| file.len()));
        items.push(Item { name: clip.name.clone(), bytes, imported: original.imported, writing });
    }
    Ok(sum(&items))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, bytes: u64, imported: bool, writing: Option<u64>) -> Item {
        Item { name: name.into(), bytes, imported, writing }
    }

    #[test]
    fn a_long_clip_moves_the_copy_while_it_is_written() {
        let items = [item("a", 30, false, Some(12)), item("b", 8, true, None), item("c", 2, false, None)];
        assert_eq!(sum(&items), Some(Copying { clip: "a".into(), checking: false, done_bytes: 20, total_bytes: 40 }));
        // Written whole and still not imported: it is read back.
        let items = [item("a", 30, false, Some(30)), item("b", 10, false, None)];
        assert_eq!(sum(&items), Some(Copying { clip: "a".into(), checking: true, done_bytes: 30, total_bytes: 40 }));
    }

    #[test]
    fn nothing_is_told_once_every_clip_is_imported_or_without_clips() {
        assert_eq!(sum(&[item("a", 30, true, None)]), None);
        assert_eq!(sum(&[]), None);
    }
}
