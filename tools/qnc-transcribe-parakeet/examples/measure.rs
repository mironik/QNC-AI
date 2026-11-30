//! Measures one model on one WAV (16 kHz, mono, 16 bit): how long the model takes to load and to
//! hear the sound, in the windows the Parakeet program uses, and what it heard, word by word with
//! its times. Reads only. It must run from beside the sherpa-onnx library.
//! Usage: measure transducer|ctc MODEL_FOLDER WAV THREADS

#[path = "../src/sherpa.rs"]
mod sherpa;

use qnc_transcribe_jobs::{quiet_pieces, segments, token_words};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [kind, folder, wav, threads] = args.as_slice() else { return Err("usage: measure transducer|ctc MODEL_FOLDER WAV THREADS".into()) };
    let threads: u32 = threads.parse().map_err(|_| "THREADS")?;
    let bytes = std::fs::read(wav).map_err(|e| e.to_string())?;
    let data = bytes.windows(4).position(|w| w == b"data").ok_or("no data chunk")? + 8;
    let samples: Vec<f32> = bytes[data..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
    let rate = 16000usize;
    let started = std::time::Instant::now();
    let folder = std::path::Path::new(folder);
    let recognizer = match kind.as_str() {
        "ctc" => sherpa::Recognizer::open_ctc(folder, threads)?,
        _ => sherpa::Recognizer::open(folder, threads)?,
    };
    let loaded = started.elapsed().as_secs_f64();
    let started = std::time::Instant::now();
    let mut said = Vec::new();
    for window in quiet_pieces(&samples, rate, 30) {
        let (tokens, _) = recognizer.decode(&samples[window.clone()], rate as u32)?;
        said.extend(segments(&token_words(&tokens, window.start as f64 / rate as f64)));
    }
    let heard = started.elapsed().as_secs_f64();
    let seconds = samples.len() as f64 / rate as f64;
    println!("sound {seconds:.1} s | load {loaded:.1} s | heard in {heard:.1} s | {:.1}x real time | threads {threads}", seconds / heard);
    for segment in &said {
        println!("{:7.2} {}", segment.start, segment.text);
    }
    if std::env::var("WORDS").is_ok() {
        for word in said.iter().flat_map(|segment| &segment.words) {
            println!("  {:7.2} {:7.2} {}", word.start, word.end, word.text);
        }
    }
    Ok(())
}
