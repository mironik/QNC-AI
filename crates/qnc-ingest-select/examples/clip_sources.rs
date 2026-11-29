//! Reads (only) a few clips of a project database and says whether the sources of this computer,
//! as Select reads them, find their media and posters. Usage: clip_sources QNC_ROOT PROJECT_DB
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = std::path::PathBuf::from(args.first().ok_or("usage: clip_sources QNC_ROOT PROJECT_DB")?);
    let db = args.get(1).ok_or("usage: clip_sources QNC_ROOT PROJECT_DB")?;
    let config = qnc_ingest_select::SelectionConfig::load(&root).map_err(|e| format!("sources: {e}"))?;
    println!("{} sources", config.sources.len());
    for source in &config.sources {
        println!("  {} serial={:?} file={:?}", source.location.uri, source.serial_number, source.location.file);
    }
    let conn = rusqlite::Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())?;
    let count: i64 = conn.query_row("SELECT count(*) FROM clips", [], |row| row.get(0)).map_err(|e| e.to_string())?;
    println!("{count} clips");
    let mut statement = conn.prepare("SELECT clip_id, name, import_status, imported_media_uri, thumbnail_uri FROM clips ORDER BY name LIMIT 3").map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, Option<String>>(2)?, row.get::<_, Option<String>>(3)?, row.get::<_, Option<String>>(4)?))).map_err(|e| e.to_string())?;
    for row in rows {
        let (id, name, status, media, poster) = row.map_err(|e| e.to_string())?;
        println!("{name} {id} status={status:?}");
        for (what, uri) in [("media", media), ("poster", poster)] {
            let Some(uri) = uri else { println!("  {what}: none"); continue };
            let found = qnc_source_reader::SourceReference::from_uri(&uri).ok().and_then(|reference| config.sources.iter().find(|source| source.location.uri == reference.source_uri()).cloned());
            let local = found.as_ref().map(|source| source.local_media_path(&uri).map(|path| path.map(|path| (path.is_file(), path))));
            println!("  {what}: {uri}\n      source found={} local={local:?}", found.is_some());
        }
    }
    Ok(())
}
