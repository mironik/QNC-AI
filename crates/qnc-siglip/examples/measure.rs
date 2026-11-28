//! How long SigLIP takes per picture: `measure <model folder> <folder of .jpg> [count]` loads the
//! model, reads `count` pictures (default 32) and times them one at a time and in batches of 4, 8
//! and 16. Reads only (user 2026-11-28: "SigLIP traje dugo ... izmjeri vrijeme").

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder, pictures, rest @ ..] = args.as_slice() else {
        return Err("measure <model folder> <folder of .jpg> [count]".into());
    };
    let count: usize = rest.first().and_then(|count| count.parse().ok()).unwrap_or(32);
    // With an ONNX Runtime library after the count, the pictures are timed on it too and compared.
    let runtime = rest.get(1).map(std::path::PathBuf::from);
    let started = std::time::Instant::now();
    let model = qnc_siglip::Siglip::load(std::path::Path::new(folder))?;
    println!("load {} ms, threads {}", started.elapsed().as_millis(), std::thread::available_parallelism().map_or(0, |n| n.get()));
    let mut files = Vec::new();
    collect(std::path::Path::new(pictures), &mut files, count);
    let started = std::time::Instant::now();
    let images: Vec<image::RgbImage> = files.iter().filter_map(|file| image::open(file).ok().map(|image| image.into_rgb8())).collect();
    println!("read {} pictures in {} ms", images.len(), started.elapsed().as_millis());
    if images.is_empty() {
        return Err("no pictures".into());
    }
    // A first picture warms the model up; it is not counted.
    model.pictures(&images[..1])?;
    for batch in [1usize, 4, 8, 16] {
        let started = std::time::Instant::now();
        for chunk in images.chunks(batch) {
            model.pictures(chunk)?;
        }
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        println!("batch {batch:>2}: {:.0} ms for {} pictures, {:.0} ms a picture", ms, images.len(), ms / images.len() as f64);
    }
    if let Some(runtime) = runtime {
        let candle: Vec<Vec<f32>> = images.chunks(8).map(|chunk| model.pictures(chunk)).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect();
        let mut onnx = qnc_siglip::Siglip::load(std::path::Path::new(folder))?;
        onnx.use_onnx(std::path::Path::new(folder), &runtime)?;
        onnx.pictures(&images[..1])?;
        let started = std::time::Instant::now();
        let vectors: Vec<Vec<f32>> = images.iter().map(|image| onnx.pictures(std::slice::from_ref(image))).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect();
        let ms = started.elapsed().as_secs_f64() * 1000.0 / images.len() as f64;
        let least = vectors.iter().zip(&candle).map(|(a, b)| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>()).fold(1.0f32, f32::min);
        println!("onnx: {ms:.0} ms a picture, least cosine to candle {least:.4}");
    }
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
