//! Brings the products of a base into a story made from it and tells the story's copied rows where
//! they are: `bring_products QNC_ROOT BASE_ID STORY_ID`. The base is only read.

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (root, base, story) = (args.next().ok_or("QNC_ROOT")?, args.next().ok_or("BASE_ID")?, args.next().ok_or("STORY_ID")?);
    let store = qnc_project_store::ProjectStore::open(std::path::Path::new(&root))?;
    let (base_file, _) = store.project_db_binding(&base)?;
    let (story_file, _) = store.project_db_binding(&story)?;
    let (files, told) = qnc_ingest_base::bring_products(&base_file, &base, &story_file, &story)?;
    println!("{files} files copied, {told} values told the story's address");
    Ok(())
}
