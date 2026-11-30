//! How far the times a language's engine gives its words are from where the words are said, and
//! how far they are once moved to the sound (`qnc-word-align`). Where a word is said is taken
//! from the letter aligner of this computer (the known words laid on the speech, 20 ms steps).
//! Reads a WAV (16 kHz, mono, 16 bit) only; it must run from beside the AI programs.
//! Usage: word_times WAV LANGUAGE FROM_SECONDS TO_SECONDS

const FPS: f64 = 50.0;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [wav, language, from, to] = args.as_slice() else { return Err("usage: word_times WAV LANGUAGE FROM_SECONDS TO_SECONDS".into()) };
    let (from, to): (f64, f64) = (from.parse().map_err(|_| "FROM")?, to.parse().map_err(|_| "TO")?);
    let bytes = std::fs::read(wav).map_err(|e| e.to_string())?;
    let data = bytes.windows(4).position(|w| w == b"data").ok_or("no data chunk")? + 8;
    let samples: Vec<f32> = bytes[data..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let heard = qnc_transcribe_run::hear_samples_with(qnc_transcribe_run::Quality::Fast, &samples, language, &cancel)?;
    let words: Vec<_> = heard.segments.iter().flat_map(|segment| &segment.words).filter(|word| word.start >= from && word.end <= to).cloned().collect();
    if words.is_empty() {
        return Err("no words in the range".into());
    }
    // Where the words are said: the letter aligner on the speech of the range, half a second wider.
    let piece_from = (from - 0.5).max(0.0);
    let piece = &samples[(piece_from * 16000.0) as usize..(((to + 0.5) * 16000.0) as usize).min(samples.len())];
    let aligner = qnc_ai_catalog::installed_letter_aligner()?;
    let program = qnc_letter_align::Aligner::for_program(&aligner.program)?;
    let request = qnc_letter_align::AlignRequest {
        model: qnc_ai_catalog::model_name(&aligner.model),
        wav: qnc_plugin_process::Bytes(qnc_transcribe_jobs::wav_bytes(piece)?),
        words: words.iter().map(|word| word.text.clone()).collect(),
    };
    // How long the laying takes: the first time with the program started and its model loaded,
    // then with the model there; and the first and the last words alone (the edges of a statement).
    let started = std::time::Instant::now();
    let laid = program.align(&request)?;
    let cold = started.elapsed().as_secs_f64();
    let started = std::time::Instant::now();
    program.align(&request)?;
    let warm = started.elapsed().as_secs_f64();
    let edge = |edge_words: &[qnc_transcribe_jobs::Word]| -> Result<f64, String> {
        let (a, b) = ((edge_words[0].start - 0.5).max(0.0), edge_words[edge_words.len() - 1].end + 0.5);
        let sound = &samples[(a * 16000.0) as usize..((b * 16000.0) as usize).min(samples.len())];
        let started = std::time::Instant::now();
        program.align(&qnc_letter_align::AlignRequest {
            model: request.model.clone(),
            wav: qnc_plugin_process::Bytes(qnc_transcribe_jobs::wav_bytes(sound)?),
            words: edge_words.iter().map(|word| word.text.clone()).collect(),
        })?;
        Ok(started.elapsed().as_secs_f64())
    };
    let few = words.len().min(3);
    let edges = edge(&words[..few])? + edge(&words[words.len() - few..])?;
    println!("laying {:.1} s of speech: {cold:.1} s the first time, {warm:.1} s with the model loaded; the first and last {few} words alone {edges:.1} s", piece.len() as f64 / 16000.0);
    // The words moved to the sound: frames of 1/50 s, four columns of the wave a frame.
    let frame = |seconds: f64| (seconds * FPS).round() as u64;
    let (window_from, window_to) = (frame(piece_from), frame(piece_from) + (piece.len() as f64 / 16000.0 * FPS) as u64);
    let column = 16000 / (FPS as usize * 4);
    let peaks: Vec<u16> = piece.chunks(column).map(|chunk| (chunk.iter().fold(0.0f32, |most, sample| most.max(sample.abs())) * 1000.0) as u16).collect();
    let spans: Vec<qnc_word_align::Span> = words.iter().map(|word| qnc_word_align::Span { from: frame(word.start), to: frame(word.end).max(frame(word.start) + 1) }).collect();
    let moved = qnc_word_align::align(window_from, window_to, &peaks, &spans);
    println!("{:<14} {:>15}   {:>13} {:>11}   {:>13} {:>11}", "word", "said (aligner)", "engine", "off ms", "moved", "off ms");
    let mut sums = [0.0f64; 4];
    let mut most = [0.0f64; 4];
    let mut counted = 0;
    for ((word, letters), moved) in words.iter().zip(&laid).zip(&moved.words) {
        let said_from = letters.letters.iter().find_map(|letter| letter.start).map(|s| s + piece_from);
        let said_to = letters.letters.iter().rev().find_map(|letter| letter.end).map(|s| s + piece_from);
        let (Some(said_from), Some(said_to)) = (said_from, said_to) else {
            println!("{:<14} not laid", word.text);
            continue;
        };
        let (moved_from, moved_to) = (moved.from as f64 / FPS, moved.to as f64 / FPS);
        let off = [word.start - said_from, word.end - said_to, moved_from - said_from, moved_to - said_to].map(|seconds| seconds * 1000.0);
        for (index, off) in off.iter().enumerate() {
            sums[index] += off.abs();
            most[index] = most[index].max(off.abs());
        }
        counted += 1;
        println!(
            "{:<14} {:7.2} {:7.2}   {:6.2} {:6.2} {:+5.0} {:+5.0}   {:6.2} {:6.2} {:+5.0} {:+5.0}",
            word.text, said_from, said_to, word.start, word.end, off[0], off[1], moved_from, moved_to, off[2], off[3]
        );
    }
    let mean = sums.map(|sum| sum / f64::from(counted.max(1)));
    println!("{counted} words | engine: start off {:.0} ms on average (most {:.0}), end {:.0} (most {:.0}) | moved: start {:.0} (most {:.0}), end {:.0} (most {:.0})", mean[0], most[0], mean[1], most[1], mean[2], most[2], mean[3], most[3]);
    Ok(())
}
