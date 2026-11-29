use super::*;

/// The lead-in and lead-out seconds of the project.
fn set_leads(path: &Path, lead_in: f64, lead_out: f64) {
    let conn = Connection::open(path).unwrap();
    conn.pragma_update(None, "journal_mode", "PERSIST").unwrap();
    let settings = serde_json::json!({ "export": { "lead_in_seconds": lead_in, "tail_seconds": lead_out } });
    conn.execute("UPDATE project_settings SET settings_json = ?1", [settings.to_string()]).unwrap();
}

/// (lead, kind, in, out, length, A1 off) of the program in order.
fn program(store: &mut Story) -> Vec<(String, String, u64, u64, u64, bool)> {
    segments(store)
        .into_iter()
        .map(|row| (row.lead, row.kind, row.in_frame, row.out_frame, row.duration_frames, row.a1_off))
        .collect()
}

fn row(lead: &str, kind: &str, range: (u64, u64), frames: u64, off: bool) -> (String, String, u64, u64, u64, bool) {
    (lead.into(), kind.into(), range.0, range.1, frames, off)
}

#[test]
fn a_ton_gets_its_picture_before_and_after_and_an_off_black_and_silence() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = imported_store(&path);
    set_leads(&path, 2.0, 2.0);
    create_segment(&mut store, "tonovi", (300, 400), (50, 1)).unwrap();
    // A Ton alone: its picture runs 2 s before and after it, without its sound.
    assert_eq!(
        program(&mut store),
        vec![
            row("in", "tonovi", (200, 300), 100, true),
            row("", "tonovi", (300, 400), 100, false),
            row("out", "tonovi", (400, 500), 100, true),
        ]
    );
    create_segment(&mut store, "offovi", (500, 600), (50, 1)).unwrap();
    let rows = program(&mut store);
    assert_eq!(rows.len(), 4);
    // The last segment is an Off: black and silence after it.
    assert_eq!((rows[3].0.as_str(), rows[3].1.as_str(), rows[3].4, rows[3].5), ("out", "offovi", 100, true));
    let Data::Markers(all) = run(&mut store, Operation::ListMarkers).unwrap() else { panic!() };
    let end = all.iter().find(|marker| marker.system_role == "program_end").unwrap().program_frame;
    assert_eq!(end, 400, "the program is the leads and the segments");
    // A lead is the owner's.
    let lead = segments(&mut store)[0].segment_id.clone();
    let refused = run(&mut store, Operation::DeleteSegment { segment_id: lead }).unwrap_err();
    assert!(refused.contains("lead-in and lead-out"), "{refused}");
}

#[test]
fn a_clip_without_enough_frames_before_its_in_is_black_for_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = imported_store(&path);
    set_leads(&path, 2.0, 0.0);
    create_segment(&mut store, "tonovi", (30, 130), (50, 1)).unwrap();
    let rows = program(&mut store);
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!((rows[0].0.as_str(), rows[0].1.as_str(), rows[0].4), ("in", "offovi", 70));
    assert_eq!(rows[1], row("in", "tonovi", (0, 30), 30, true));
    assert_eq!(rows[2].0, "");
}

#[test]
fn a_new_first_segment_keeps_the_lead_in_and_a_longer_lead_in_moves_the_markers() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = imported_store(&path);
    set_leads(&path, 2.0, 2.0);
    create_segment(&mut store, "offovi", (300, 400), (50, 1)).unwrap();
    create_segment(&mut store, "tonovi", (500, 600), (50, 1)).unwrap();
    marker(&mut store, 150).unwrap();
    assert_eq!(markers(&mut store), vec![150]);
    // The second segment moves first: the lead-in follows it, as long as before.
    let second = segments(&mut store)[2].segment_id.clone();
    run(&mut store, Operation::MoveSegment { segment_id: second, up: true }).unwrap();
    let rows = program(&mut store);
    assert_eq!(rows[0], row("in", "tonovi", (400, 500), 100, true));
    assert_eq!(rows[1].2, 500);
    assert_eq!(markers(&mut store), vec![150]);
    // A lead-in of 3 s moves everything after it by 1 s on the next edit.
    set_leads(&path, 3.0, 2.0);
    create_segment(&mut store, "offovi", (700, 710), (50, 1)).unwrap();
    assert_eq!(program(&mut store)[0].4, 150);
    assert_eq!(markers(&mut store), vec![200]);
}

#[test]
fn a_story_without_lead_settings_is_not_edited() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = imported_store(&path);
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "journal_mode", "PERSIST").unwrap();
    conn.execute("UPDATE project_settings SET settings_json = '{}'", []).unwrap();
    drop(conn);
    let refused = create_segment(&mut store, "tonovi", (300, 400), (50, 1)).unwrap_err();
    assert!(refused.contains("lead_in_seconds"), "{refused}");
    assert!(segments(&mut store).is_empty());
}

/// Audit 2026-10-25: a shorter lead-out left a user's marker past the end of the story,
/// and its slot past the program.
#[test]
fn a_shorter_lead_out_takes_the_markers_past_the_new_end_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = imported_store(&path);
    set_leads(&path, 0.0, 2.0);
    create_segment(&mut store, "offovi", (300, 400), (50, 1)).unwrap();
    // In the lead-out: the segment is 0..100, the lead-out 100..200.
    marker(&mut store, 150).unwrap();
    assert_eq!(markers(&mut store), vec![150]);
    // No lead-out any more: the next edit makes the story 0..100, the marker at 150 goes.
    set_leads(&path, 0.0, 0.0);
    marker(&mut store, 50).unwrap();
    assert_eq!(markers(&mut store), vec![50]);
}

#[test]
fn every_s_story_version_is_a_story_of_its_own_with_its_leads_as_the_story() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.db");
    drop(imported_store(&path));
    set_leads(&path, 2.0, 2.0);
    let main = qnc_db_broker::ProjectDbTarget::from_owner_binding(&path, "qnc://local/db/project_db/p1").unwrap();
    let draft = main.draft_story(1);
    let segment = |kind: &str, range: (u64, u64)| Operation::CreateSegment {
        project_id: "p1".into(),
        kind: kind.into(),
        clip_id: "c1".into(),
        in_frame: range.0,
        out_frame: range.1,
        fps_num: 50,
        fps_den: 1,
        a1_source_channel: 0,
        a1_level_db: 0,
        a1_off: false,
        a2_source_channel: 1,
        a2_level_db: 0,
        a2_off: false,
        level_keys: Vec::new(),
    };
    StoryWriter::start(draft.clone()).unwrap().call(&segment("offovi", (300, 400))).unwrap();
    let draft_rows = StoryReader::open(&draft).unwrap().list_segments().unwrap();
    // User 2026-11-25: the S-Story is built as the Story: a lead-in before its first clip and a
    // lead-out after its last (an OFF: black and silence).
    let shown: Vec<_> = draft_rows.iter().map(|row| (row.lead.as_str(), row.kind.as_str(), row.in_frame)).collect();
    assert_eq!(shown, vec![("in", "offovi", 300), ("", "offovi", 300), ("out", "offovi", 300)]);
    // The Story did not get it, and gets its own leads when it is written.
    assert!(StoryReader::open(&main).unwrap().list_segments().unwrap().is_empty());
    StoryWriter::start(main.clone()).unwrap().call(&segment("tonovi", (300, 400))).unwrap();
    let main_rows = StoryReader::open(&main).unwrap().list_segments().unwrap();
    assert_eq!(main_rows.iter().filter(|row| !row.lead.is_empty()).count(), 2);
    assert_eq!(StoryReader::open(&draft).unwrap().list_segments().unwrap().len(), 3, "the Story did not touch the version");
    assert!(path.with_file_name(qnc_db_broker::draft_file(1)).is_file());
    // Another version is another story: version 1 is not in it.
    assert!(StoryReader::open(&main.draft_story(2)).unwrap().list_segments().unwrap().is_empty());
}

/// User 2026-10-31: in the S-Story every clip is a slot. Its markers are the clips' borders, and
/// the slot's edits write the clip: a longer slot makes the story longer, a shorter one shorter,
/// a marker moved whole is a roll of its two clips, a slot moved whole keeps its clip.
#[test]
fn in_an_s_story_every_clip_is_a_slot_and_the_slot_edits_write_the_clip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.db");
    drop(imported_store(&path));
    let main = qnc_db_broker::ProjectDbTarget::from_owner_binding(&path, "qnc://local/db/project_db/p1").unwrap();
    let draft = main.draft_story(1);
    let writer = StoryWriter::start(draft.clone()).unwrap();
    for (kind, range) in [("tonovi", (300, 400)), ("offovi", (500, 600)), ("tonovi", (700, 800))] {
        writer
            .call(&Operation::CreateSegment {
                project_id: "p1".into(),
                kind: kind.into(),
                clip_id: "c1".into(),
                in_frame: range.0,
                out_frame: range.1,
                fps_num: 50,
                fps_den: 1,
                a1_source_channel: 0,
                a1_level_db: 0,
                a1_off: false,
                a2_source_channel: 1,
                a2_level_db: 0,
                a2_off: false,
                level_keys: Vec::new(),
            })
            .unwrap();
    }
    let read = || StoryReader::open(&draft).unwrap();
    let ranges = || read().list_segments().unwrap().iter().map(|row| (row.in_frame, row.out_frame)).collect::<Vec<_>>();
    let slots = || read().list_slots().unwrap().iter().map(|slot| (slot.slot_id.clone(), slot.start_frame, slot.end_frame)).collect::<Vec<_>>();
    let spans = || slots().iter().map(|(_, start, end)| (*start, *end)).collect::<Vec<_>>();
    assert_eq!(spans(), vec![(0, 100), (100, 200), (200, 300)], "a slot for every clip");
    // The first slot's end 10 later: the clip is longer, so is the story.
    writer.call(&Operation::TrimSlot { slot_id: slots()[0].0.clone(), start: false, frames: 10 }).unwrap();
    assert_eq!(ranges(), vec![(300, 410), (500, 600), (700, 800)]);
    assert_eq!(spans(), vec![(0, 110), (110, 210), (210, 310)]);
    // The last slot's start 5 shorter: the clip starts later, the story is shorter.
    writer.call(&Operation::TrimSlot { slot_id: slots()[2].0.clone(), start: true, frames: -5 }).unwrap();
    assert_eq!(ranges(), vec![(300, 410), (500, 600), (705, 800)]);
    assert_eq!(spans(), vec![(0, 110), (110, 210), (210, 305)]);
    // The marker between the first two clips 10 later: a roll, the story keeps its length.
    let marker = read().list_markers().unwrap().into_iter().find(|marker| marker.program_frame == 110).unwrap().marker_id;
    writer.call(&Operation::MoveMarker { marker_id: marker, program_frame: 120 }).unwrap();
    assert_eq!(ranges(), vec![(300, 420), (510, 600), (705, 800)]);
    assert_eq!(spans(), vec![(0, 120), (120, 210), (210, 305)]);
    // The middle slot 5 later as a whole: it keeps its clip, the one before plays on, the one
    // after starts later.
    writer.call(&Operation::MoveSlot { slot_id: slots()[1].0.clone(), start_frame: 125 }).unwrap();
    assert_eq!(ranges(), vec![(300, 425), (510, 600), (710, 800)]);
    assert_eq!(spans(), vec![(0, 125), (125, 215), (215, 305)]);
}

/// User 2026-11-25: in the S-Story with its leads the IN of the first clip and the OUT of the last
/// stand inside their rows (after the lead-in, before the lead-out): the markers are the story's
/// start and end, the borders of two clips and nothing at the borders of a lead.
#[test]
fn the_markers_of_an_s_story_with_leads_are_the_borders_of_its_clips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.db");
    drop(imported_store(&path));
    set_leads(&path, 2.0, 2.0);
    let main = qnc_db_broker::ProjectDbTarget::from_owner_binding(&path, "qnc://local/db/project_db/p1").unwrap();
    let draft = main.draft_story(1);
    let segment = |range: (u64, u64)| Operation::CreateSegment {
        project_id: "p1".into(),
        kind: "tonovi".into(),
        clip_id: "c1".into(),
        in_frame: range.0,
        out_frame: range.1,
        fps_num: 50,
        fps_den: 1,
        a1_source_channel: 0,
        a1_level_db: 0,
        a1_off: false,
        a2_source_channel: 1,
        a2_level_db: 0,
        a2_off: false,
        level_keys: Vec::new(),
    };
    let writer = StoryWriter::start(draft.clone()).unwrap();
    writer.call(&segment((300, 400))).unwrap();
    writer.call(&segment((500, 600))).unwrap();
    let mut reader = StoryReader::open(&draft).unwrap();
    let rows = reader.list_segments().unwrap();
    assert_eq!(rows.iter().map(|row| row.lead.as_str()).collect::<Vec<_>>(), ["in", "", "", "out"]);
    let markers: Vec<u64> = reader.list_markers().unwrap().iter().map(|marker| marker.program_frame).collect();
    // Lead-in 100 frames (2 s at 50p), two clips of 100, lead-out 100.
    assert_eq!(markers, vec![0, 200, 400], "the start, the border of the two clips, the end");
}

/// The project's helpers of a new join, in frames of the timecode.
fn set_join_helper(path: &Path, l: u32, j: u32) {
    let conn = Connection::open(path).unwrap();
    conn.pragma_update(None, "journal_mode", "PERSIST").unwrap();
    let settings = serde_json::json!({ "export": { "lead_in_seconds": 0, "tail_seconds": 0 }, "edit": { "join_l_tc_frames": l, "join_j_tc_frames": j } });
    conn.execute("UPDATE project_settings SET settings_json = ?1", [settings.to_string()]).unwrap();
}

#[test]
fn a_new_join_takes_the_projects_helper_and_keeps_it_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = imported_store(&path);
    // No helper (the locked templates): a join is a plain cut.
    create_segment(&mut store, "tonovi", (100, 200), (50, 1)).unwrap();
    create_segment(&mut store, "tonovi", (300, 400), (50, 1)).unwrap();
    let sound = |store: &mut Story| segments(store).into_iter().map(|row| (row.a1_lead_frames, row.a1_tail_frames)).collect::<Vec<_>>();
    assert_eq!(sound(&mut store), vec![(0, 0), (0, 0)]);
    // An L of 2 and a J of 3 timecode frames: in a story of 50 pictures a second, 4 and 6 pictures,
    // on the segment before (its L) and on the new one (its J).
    set_join_helper(&path, 2, 3);
    create_segment(&mut store, "tonovi", (500, 600), (50, 1)).unwrap();
    assert_eq!(sound(&mut store), vec![(0, 0), (0, 4), (6, 0)], "only the new join takes it; what was made stays");
    // The A1 of a Ton never goes into an Off: that side takes none, the other does not exist.
    create_segment(&mut store, "offovi", (700, 800), (50, 1)).unwrap();
    assert_eq!(sound(&mut store)[2..], [(6, 0), (6, 0)]);
    // What is written no longer follows the setting.
    set_join_helper(&path, 0, 0);
    create_segment(&mut store, "offovi", (800, 900), (50, 1)).unwrap();
    assert_eq!(sound(&mut store)[..3], [(0, 0), (0, 4), (6, 0)]);
    assert_eq!(sound(&mut store)[4], (0, 0));
}
