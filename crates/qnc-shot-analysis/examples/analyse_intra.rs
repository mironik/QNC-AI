//! The shot analysis from a clip's intra strip, timed: `analyse_intra <ffmpeg> <original> <folder> [rate]`
//! makes the strip in `folder` when it is not there (the original only read), then analyses it.

use std::sync::atomic::AtomicBool;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [ffmpeg, original, folder, rest @ ..] = args.as_slice() else {
        return Err("analyse_intra <ffmpeg> <original> <folder> [rate]".into());
    };
    let rate: f64 = rest.first().and_then(|rate| rate.parse().ok()).unwrap_or(50.0);
    let (root, cancel) = (std::path::Path::new(folder), AtomicBool::new(false));
    if !qnc_intra_strip::ready(root, "clip") {
        let started = std::time::Instant::now();
        let made = qnc_intra_strip::make(std::path::Path::new(ffmpeg), std::path::Path::new(original), root, "clip", 0, &cancel)?;
        println!("intra strip {made} pictures in {} ms", started.elapsed().as_millis());
    }
    let mut strip = qnc_intra_strip::IntraStrip::open(root, "clip").ok_or("no intra strip")?;
    let pace = qnc_shot_analysis::Pace { player_plays: &|| false, wanted: &|| None, takes: &|_| true, workers: &qnc_shot_analysis::most_workers, cancel: &cancel };
    let started = std::time::Instant::now();
    let found = qnc_shot_analysis::analyse_intra(&mut strip, rate, &pace)?;
    println!("analysis from the intra strip: pictures={} shots={} parts={} ms={}", found.pictures, found.shots.len(), found.parts.len(), started.elapsed().as_millis());
    Ok(())
}
