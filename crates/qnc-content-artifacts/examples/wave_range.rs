//! Prints (read only) the stored A1 peaks of a clip of the active project over a range of its
//! frames, one line a frame. `cargo run --example wave_range -- <QNC root> <clip id> <frames of the clip> <from> <to>`.

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [root, clip, frames, from, to] = args.as_slice() else { return Err("usage: wave_range ROOT CLIP FRAMES FROM TO".into()) };
    let (frames, from, to): (u64, u64, u64) = (frames.parse().map_err(|_| "FRAMES")?, from.parse().map_err(|_| "FROM")?, to.parse().map_err(|_| "TO")?);
    let active = qnc_active_project_read::ActiveProjectReader::from_root(std::path::Path::new(root)).map_err(|e| e.to_string())?;
    let snapshot = active.read().map_err(|e| e.to_string())?;
    let target = qnc_db_broker::ProjectDbTarget::for_project(active.settings_reader(), &snapshot.settings)?;
    let record = qnc_artifact_db::ArtifactReader::open(&target)?.read_wave(clip)?.ok_or("no wave")?;
    println!("peaks={} version={} status={}", record.a1_peaks.len(), record.render_version, record.status);
    for frame in from..to {
        let at = (frame as usize * record.a1_peaks.len()) / frames.max(1) as usize;
        let peak = record.a1_peaks.get(at).copied().unwrap_or(0.0);
        println!("{frame:>6} {peak:.3} {}", "#".repeat((peak * 120.0) as usize));
    }
    Ok(())
}
