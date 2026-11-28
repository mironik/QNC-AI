//! The statements of an Ingest base in the project that took it (user 2026-11-24: "izjave mogu
//! ostati u bazi... kad se kreira projekt, to se kopira i u projekt"). A statement is light: its
//! clip, IN/OUT, parts, caption and the stills of its IN and OUT. A project made from a base (Script,
//! breaking news) Selects the base as a card, so its clips have ids of their own: a statement is
//! copied once its clip (found by its original) is imported in the project, with the base's stills
//! (the base keeps them), whole or not at all. A statement of the base is taken once (user
//! 2026-11-28): the project remembers it, so one removed or changed there stays as it is, and this
//! may run after every import. The base is only read.

use std::collections::HashMap;
use std::path::Path;

use qnc_db_broker::ProjectDbTarget;

pub const MODULE_ID: &str = "qnc.module.base-statements";

/// What a copy did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Copied {
    /// Statements written into the project now.
    pub copied: usize,
    /// Statements whose clip is not imported in the project yet (a later run copies them).
    pub waiting: usize,
}

/// The database of the project (or base) `project_id`.
fn target_of(root: &Path, project_id: &str) -> Result<(ProjectDbTarget, qnc_content_read::ContentReader), String> {
    let reader = qnc_work_settings::SettingsReader::from_root(root).map_err(|error| error.to_string())?.with_project(project_id);
    let settings = qnc_active_project_read::ActiveProjectReader::from_settings_reader(reader.clone()).read().map_err(|error| error.to_string())?.settings;
    let target = ProjectDbTarget::for_project(&reader, &settings)?;
    let content = qnc_content_read::ContentReader::for_project(&reader, &settings)?;
    Ok((target, content))
}

/// Copies into the project `story_id` the statements of the `bases` it took (their ids).
pub fn copy(root: &Path, story_id: &str, bases: &[String]) -> Result<Copied, String> {
    let bases = bases.to_vec();
    if bases.is_empty() {
        return Ok(Copied::default());
    }
    let (story, content) = target_of(root, story_id)?;
    // A clip is the same clip by its original (two cameras may name clips alike, user 2026-11-28).
    let imported: HashMap<String, String> = qnc_content_read::clip_originals_of_file(content.database_file())?.into_iter().filter(|clip| clip.imported).map(|clip| (clip.original_uri, clip.clip_id)).collect();
    let mut done = Copied::default();
    for base in bases {
        let (base_target, base_content) = target_of(root, &base)?;
        let originals: HashMap<String, String> = qnc_content_read::clip_originals_of_file(base_content.database_file())?.into_iter().map(|clip| (clip.clip_id, clip.original_uri)).collect();
        for shot in qnc_virtual_shots::list_shorts(&base_target)?.into_iter().filter(|shot| !shot.b_roll) {
            let in_story = |clip_id: &str| originals.get(clip_id).and_then(|original| imported.get(original)).cloned();
            let Some(clip) = in_story(&shot.clip_id) else {
                done.waiting += 1;
                continue;
            };
            let parts: Option<Vec<qnc_virtual_shots::ShotPart>> = shot.parts.iter().map(|part| in_story(&part.clip_id).map(|clip_id| qnc_virtual_shots::ShotPart { clip_id, ..part.clone() })).collect();
            let Some(parts) = parts else {
                done.waiting += 1;
                continue;
            };
            // Once, whole (AGENTS 3a "Izjave"): a statement taken before is never written again, so
            // one removed or changed in the project stays as it is.
            let from = qnc_virtual_shots::FromBase {
                base_id: base.clone(),
                base_shot_id: shot.shot_id.clone(),
                project_id: story_id.to_string(),
                clip_id: clip,
                name: shot.name.clone(),
                in_frame: shot.in_frame,
                out_frame: shot.out_frame,
                stills: shot.in_still_uri.clone().zip(shot.out_still_uri.clone()),
                caption_name: shot.caption_name.clone(),
                caption_role: shot.caption_role.clone(),
                parts,
            };
            if qnc_virtual_shots::take_from_base_now(&story, from)?.is_some() {
                done.copied += 1;
            }
        }
    }
    Ok(done)
}
