//! Proof of the intra strip (user 2026-11-28: "taj intraklip bi služio kao remote kontroler za
//! player"): every picture of an original made a small JPEG at SigLIP's size and kept in a strip
//! (the AI shots' format), then 200 pictures read at random as the zoom would ask them.
//! `intra_strip <ffmpeg> <original> <folder>` reads the original only and writes the strip in
//! `folder`.

use std::io::{Read, Seek, SeekFrom};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [ffmpeg, original, folder] = args.as_slice() else {
        return Err("intra_strip <ffmpeg> <original> <folder>".into());
    };
    let folder = std::path::Path::new(folder);
    let [width, height] = qnc_shot_analysis::LOOK_SIZE;
    let started = std::time::Instant::now();
    // Every picture as it is in the original (no frame dropped or repeated), JPEG after JPEG.
    let out = std::process::Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-threads", "0", "-i", original, "-an", "-fps_mode", "passthrough"])
        .args(["-vf", &format!("scale={width}:{height}:flags=bilinear,format=yuvj420p"), "-c:v", "mjpeg", "-q:v", "5", "-f", "image2pipe", "-"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let decoded = started.elapsed();
    let jpegs = split_jpegs(&out.stdout);
    let pictures: Vec<(u64, Vec<u8>)> = jpegs.into_iter().enumerate().map(|(frame, jpeg)| (frame as u64, jpeg.to_vec())).collect();
    let strip = qnc_shot_analysis::write_strip(folder, "qnc://local/example", "intra", &pictures).map_err(|e| e.to_string())?;
    let file = folder.join("intra").join(qnc_shot_analysis::STRIP_FILE);
    let bytes = std::fs::metadata(&file).map_err(|e| e.to_string())?.len();
    println!("made {} pictures in {} ms (decode {} ms), {} MB, {:.1} KB a picture", strip.pictures.len(), started.elapsed().as_millis(), decoded.as_millis(), bytes / 1_048_576, bytes as f64 / 1024.0 / strip.pictures.len().max(1) as f64);
    // 200 pictures at random, each read from the file by its place and decoded, as the zoom would.
    let mut handle = std::fs::File::open(&file).map_err(|e| e.to_string())?;
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut times = Vec::new();
    for _ in 0..200 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let picture = strip.pictures[(seed % strip.pictures.len() as u64) as usize];
        let started = std::time::Instant::now();
        handle.seek(SeekFrom::Start(picture.offset)).map_err(|e| e.to_string())?;
        let mut jpeg = vec![0u8; picture.len as usize];
        handle.read_exact(&mut jpeg).map_err(|e| e.to_string())?;
        let image = qnc_image_assets::decode_thumbnail_within(&jpeg, [width, height])?;
        assert_eq!(image.size, [width as usize, height as usize]);
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!("a picture read and decoded: median {:.2} ms, p90 {:.2} ms, most {:.2} ms", times[times.len() / 2], times[times.len() * 9 / 10], times[times.len() - 1]);
    Ok(())
}

/// The JPEGs of an MJPEG stream, each from its start (FF D8) to its end (FF D9).
fn split_jpegs(stream: &[u8]) -> Vec<&[u8]> {
    let mut jpegs = Vec::new();
    let mut start = None;
    let mut at = 0;
    while at + 1 < stream.len() {
        match (stream[at], stream[at + 1], start) {
            (0xFF, 0xD8, None) => start = Some(at),
            (0xFF, 0xD9, Some(from)) => {
                jpegs.push(&stream[from..at + 2]);
                start = None;
            }
            _ => {}
        }
        at += 1;
    }
    jpegs
}
