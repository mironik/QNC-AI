//! The guest only reads (user 2026-12-26). A program of its own: the guest is a state of the whole
//! program, so no other test runs beside this one.

use std::path::Path;

use qnc_db_broker::{Access, ProjectDbTarget};
use qnc_project_store::ProjectStore;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let to = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}

/// Every row of every table of the database, as text.
fn rows(file: &Path) -> Vec<String> {
    let conn = rusqlite::Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let names: Vec<String> = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").unwrap().query_map([], |row| row.get(0)).unwrap().flatten().collect();
    let mut all = Vec::new();
    for name in names {
        let mut read = conn.prepare(&format!("SELECT * FROM \"{name}\"")).unwrap();
        let width = read.column_count();
        let mut found = read.query([]).unwrap();
        while let Some(row) = found.next().unwrap() {
            all.push(format!("{name} {:?}", (0..width).map(|at| row.get::<_, rusqlite::types::Value>(at).unwrap()).collect::<Vec<_>>()));
        }
    }
    all
}

#[test]
fn the_guest_opens_a_project_for_themselves_and_every_write_is_refused() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::env::temp_dir().join(format!("qnc-guest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for dir in ["contracts", "seed", "catalogs"] {
        copy(&repo.join(dir), &root.join(dir));
    }
    std::fs::write(root.join("AGENTS.md"), "test\n").unwrap();
    std::fs::write(root.join("Cargo.toml"), "# test\n").unwrap();
    std::fs::create_dir_all(root.join("data")).unwrap();
    qnc_ingest_base::set_folder(&root, &root.join("bases")).unwrap();
    let base = qnc_ingest_base::current(&root).unwrap();
    let (templates, chosen) = qnc_ingest_base::templates(&root).unwrap();
    let story = qnc_ingest_base::take_for_story(&root, &base.id, "Prilog", &templates[chosen].0).unwrap();
    let store = ProjectStore::open(&root).unwrap();
    store.open_project(&base.id).unwrap();
    let (file, uri) = store.project_db_binding(&story).unwrap();
    let db_uri = qnc_db_broker::project_db_uri(&uri).unwrap();
    let registry = root.join("data/qnc-projects.db");
    let shots = || vec![qnc_virtual_shots::VirtualShotsModule::factory()];
    let save = serde_json::json!({ "kind": "undo" });
    let before = (rows(&registry), rows(&file));

    qnc_user_settings::enter_as_guest();
    assert_eq!(qnc_ingest_base::open_story(&root, &story).unwrap(), "Prilog");
    let active = || ProjectStore::open(&root).unwrap().list_projects().unwrap().into_iter().find(|row| row.active).unwrap().project_id;
    assert_eq!(active(), story, "open for the guest");
    assert!(qnc_ingest_base::active_is_story(&root) && !qnc_ingest_base::active_is_base(&root));
    assert_eq!(qnc_work_settings::SettingsReader::from_root(&root).unwrap().read().unwrap().project_id, story, "and read by the forms");
    assert!(qnc_ingest_base::my_stories(&root).unwrap().contains(&story), "the guest sees every project");

    let refused = |what: &str, result: Result<(), String>| assert_eq!(result.unwrap_err(), qnc_ui_text::text("users.guest_reads"), "{what}");
    let mut store = ProjectStore::open(&root).unwrap();
    refused("a project deleted", store.delete_project(&story).map(drop));
    refused("a template chosen", store.set_selected_template(&templates[0].0));
    refused("the projects' folder", store.set_projects_root(root.join("elsewhere")));
    refused("a project made", qnc_ingest_base::take_for_story(&root, &base.id, "Drugi", &templates[chosen].0).map(drop));
    refused("a base named", qnc_ingest_base::set_info(&root, &base.id, "Naziv", "", ""));
    refused("clips taken", qnc_ingest_base::take_clips(&root, &story, &base.id, &["c1".into()]));
    refused("a base opened to go on", qnc_ingest_base::continue_story(&root, &base.id, &story).map(drop));
    let mut project = ProjectDbTarget::from_owner_binding(&file, &db_uri).unwrap().open(Access::ReadWrite, shots()).unwrap();
    refused("a statement written", project.execute(qnc_virtual_shots::MODULE_ID, save).map(drop));
    qnc_virtual_shots::list_shorts(&ProjectDbTarget::from_owner_binding(&file, &db_uri).unwrap()).unwrap();
    let content = qnc_content_store::content_uri(&uri).unwrap();
    let mut clips = qnc_content_store::ContentTarget::from_owner_binding(&file, &content).unwrap().open(qnc_content_store::Access::ReadWrite).unwrap();
    refused("a clip chosen", clips.select(vec!["c1".into()], true));
    clips.stats().unwrap();
    assert!(qnc_user_settings::write(&root, "wheel.json", "{}").is_err());

    assert!((rows(&registry), rows(&file)) == before, "nothing changed in the registry or the project");
    assert!(!file.with_file_name("story-draft-1.db").exists());
    let _ = std::fs::remove_dir_all(&root);
}
