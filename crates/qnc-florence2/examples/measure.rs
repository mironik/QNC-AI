//! Where Florence-2 spends its time: `measure <model folder> <onnxruntime library> <folder of .jpg> [count] [threads]`
//! captions `count` pictures (default 8) on the processor and prints each part's time. Reads only
//! (user 2026-11-28: "izmjeri gdje Florence troši vrijeme").

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder, runtime, pictures, rest @ ..] = args.as_slice() else {
        return Err("measure <model folder> <onnxruntime library> <folder of .jpg> [count] [threads]".into());
    };
    let count: usize = rest.first().and_then(|n| n.parse().ok()).unwrap_or(8);
    let threads: usize = rest.get(1).and_then(|n| n.parse().ok()).unwrap_or(4);
    let started = std::time::Instant::now();
    let mut model = qnc_florence2::Florence::load(std::path::Path::new(folder), std::path::Path::new(runtime), threads, false)?;
    println!("load {} ms, threads {threads}", started.elapsed().as_millis());
    let mut files = Vec::new();
    collect(std::path::Path::new(pictures), &mut files, count + 1);
    let images: Vec<image::RgbImage> = files.iter().filter_map(|file| image::open(file).ok().map(|image| image.into_rgb8())).collect();
    // The first caption warms it up; it is not counted.
    model.caption(&images[0])?;
    let mut sum = qnc_florence2::Times::default();
    let mut total = 0u128;
    for image in &images[1..] {
        let started = std::time::Instant::now();
        let text = model.caption(image)?;
        let all = started.elapsed().as_millis();
        let t = model.last;
        println!("{all:>5} ms: picture {} vision {} encoder {} decoder {} ({} tokens, {} ms a token) | {}", t.picture_ms, t.vision_ms, t.encoder_ms, t.decoder_ms, t.tokens, t.decoder_ms / t.tokens.max(1) as u128, text.chars().take(70).collect::<String>());
        total += all;
        sum = qnc_florence2::Times { picture_ms: sum.picture_ms + t.picture_ms, vision_ms: sum.vision_ms + t.vision_ms, encoder_ms: sum.encoder_ms + t.encoder_ms, decoder_ms: sum.decoder_ms + t.decoder_ms, tokens: sum.tokens + t.tokens };
    }
    let n = (images.len() - 1).max(1) as u128;
    println!("mean {} ms: picture {} vision {} encoder {} decoder {} ({} tokens)", total / n, sum.picture_ms / n, sum.vision_ms / n, sum.encoder_ms / n, sum.decoder_ms / n, sum.tokens as u128 / n);
    Ok(())
}

fn collect(folder: &std::path::Path, files: &mut Vec<std::path::PathBuf>, count: usize) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        if files.len() >= count {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            collect(&path, files, count);
        } else if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("jpg")) {
            files.push(path);
        }
    }
}
