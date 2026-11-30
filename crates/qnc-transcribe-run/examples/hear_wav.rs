//! What the engine this computer's AI catalog gives a language hears in a WAV (16 kHz, mono,
//! 16 bit), through the transcription program itself, with the time it took. Reads only; it must
//! run from beside the transcription programs. Usage: hear_wav WAV LANGUAGE

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [wav, language] = args.as_slice() else { return Err("usage: hear_wav WAV LANGUAGE".into()) };
    let bytes = std::fs::read(wav).map_err(|e| e.to_string())?;
    let data = bytes.windows(4).position(|w| w == b"data").ok_or("no data chunk")? + 8;
    let samples: Vec<f32> = bytes[data..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
    let engines = qnc_ai_catalog::installed_transcribers_in(language, qnc_ai_catalog::Quality::Fast)?;
    println!("engine {}", engines.iter().map(|engine| engine.id.as_str()).collect::<Vec<_>>().join(", "));
    let started = std::time::Instant::now();
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let heard = qnc_transcribe_run::hear_samples_with(qnc_transcribe_run::Quality::Fast, &samples, language, &cancel)?;
    println!("sound {:.1} s heard in {:.1} s", samples.len() as f64 / 16000.0, started.elapsed().as_secs_f64());
    for segment in &heard.segments {
        println!("{:7.2} {}", segment.start, segment.text);
        if std::env::var("WORDS").is_ok() {
            for word in &segment.words {
                println!("    {:7.2} {:7.2} {}", word.start, word.end, word.text);
            }
        }
    }
    Ok(())
}
