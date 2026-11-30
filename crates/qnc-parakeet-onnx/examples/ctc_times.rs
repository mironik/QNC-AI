//! Measures the times of the words when they are laid on the CTC output of the Croatian
//! FastConformer (frames of 80 ms) against where the letter aligner of this computer (wav2vec2,
//! 20 ms) says they are said. The words are those the language's engine heard. Reads a WAV
//! (16 kHz, mono, 16 bit) and the model only; it must run from beside the AI programs.
//! Usage: ctc_times WAV FROM_SECONDS TO_SECONDS MODEL.onnx TOKENS.txt ONNXRUNTIME.dll

use ort::session::Session;
use ort::value::Tensor;

const MELS: usize = 80;
const FFT: usize = 512;
const WINDOW: usize = 400;
const HOP: usize = 160;
const FRAME: f64 = 0.08;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [wav, from, to, model, tokens, runtime] = args.as_slice() else { return Err("usage: ctc_times WAV FROM TO MODEL.onnx TOKENS.txt ONNXRUNTIME.dll".into()) };
    let (from, to): (f64, f64) = (from.parse().map_err(|_| "FROM")?, to.parse().map_err(|_| "TO")?);
    let bytes = std::fs::read(wav).map_err(err)?;
    let data = bytes.windows(4).position(|w| w == b"data").ok_or("no data chunk")? + 8;
    let samples: Vec<f32> = bytes[data..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
    // WAVE=1: only the loudness of the range, every 20 ms (to see by eye where the voice is).
    if std::env::var("WAVE").is_ok() {
        for (index, chunk) in samples[(from * 16000.0) as usize..((to * 16000.0) as usize).min(samples.len())].chunks(320).enumerate() {
            let loud = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
            println!("{:7.2} {:6.0} {}", from + index as f64 * 0.02, loud * 10000.0, "#".repeat((loud * 400.0).min(70.0) as usize));
        }
        return Ok(());
    }
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let heard = qnc_transcribe_run::hear_samples_with(qnc_transcribe_run::Quality::Fast, &samples, "hr", &cancel)?;
    let words: Vec<_> = heard.segments.iter().flat_map(|segment| &segment.words).filter(|word| word.start >= from && word.end <= to).cloned().collect();
    if words.is_empty() {
        return Err("no words in the range".into());
    }
    let piece_from = (from - 0.5).max(0.0);
    let piece = &samples[(piece_from * 16000.0) as usize..(((to + 0.5) * 16000.0) as usize).min(samples.len())];
    // Where the words are said: the letter aligner.
    let aligner = qnc_ai_catalog::installed_letter_aligner()?;
    let program = qnc_letter_align::Aligner::for_program(&aligner.program)?;
    let laid = program.align(&qnc_letter_align::AlignRequest {
        model: qnc_ai_catalog::model_name(&aligner.model),
        wav: qnc_plugin_process::Bytes(qnc_transcribe_jobs::wav_bytes(piece)?),
        words: words.iter().map(|word| word.text.clone()).collect(),
    })?;
    // The CTC output of the piece.
    let vocab = read_tokens(std::path::Path::new(tokens))?;
    let blank = vocab.iter().position(|token| token == "<blk>").ok_or("no <blk>")?;
    ort::init_from(runtime.as_str()).commit().map_err(err)?;
    let mut session = Session::builder().and_then(|b| b.with_intra_threads(2)).and_then(|b| b.commit_from_file(model)).map_err(err)?;
    let started = std::time::Instant::now();
    let (features, frames) = mel(piece);
    let featured = started.elapsed().as_secs_f64();
    let out = session
        .run(ort::inputs![
            "audio_signal" => Tensor::from_array(([1usize, MELS, frames], features)).map_err(err)?,
            "length" => Tensor::from_array(([1usize], vec![frames as i64])).map_err(err)?
        ])
        .map_err(err)?;
    let (shape, data) = out["logprobs"].try_extract_tensor::<f32>().map_err(err)?;
    let (steps, width) = (shape[1] as usize, shape[2] as usize);
    let ran = started.elapsed().as_secs_f64();
    let probs: Vec<&[f32]> = (0..steps).map(|t| &data[t * width..(t + 1) * width]).collect();
    // What the CTC output says by itself (shows the features are right).
    let mut greedy = String::new();
    let mut last = blank;
    for frame in &probs {
        let best = frame.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(blank, |(i, _)| i);
        if best != blank && best != last {
            greedy.push_str(&vocab[best].replace('\u{2581}', " "));
        }
        last = best;
    }
    println!("ctc alone: {}", greedy.trim());
    // The words as the model's pieces, laid on the output.
    let mut path: Vec<(usize, usize)> = Vec::new();
    for (index, word) in words.iter().enumerate() {
        for piece in pieces(&vocab, &word.text) {
            path.push((piece, index));
        }
    }
    let started = std::time::Instant::now();
    let spans = lay(&probs, blank, &path, words.len()).ok_or("the words cannot be laid")?;
    let laying = started.elapsed().as_secs_f64();
    println!("{:.1} s of speech: features {featured:.2} s, model {:.2} s, laying {laying:.3} s", piece.len() as f64 / 16000.0, ran - featured);
    println!("{:<14} {:>15}   {:>13} {:>11}   {:>13} {:>11}", "word", "said (aligner)", "engine", "off ms", "ctc laid", "off ms");
    let (mut sums, mut most, mut counted) = ([0.0f64; 4], [0.0f64; 4], 0);
    let mut within = [0u32; 2];
    for ((word, letters), span) in words.iter().zip(&laid).zip(&spans) {
        let said_from = letters.letters.iter().find_map(|letter| letter.start).map(|s| s + piece_from);
        let said_to = letters.letters.iter().rev().find_map(|letter| letter.end).map(|s| s + piece_from);
        let (Some(said_from), Some(said_to), Some((a, b))) = (said_from, said_to, *span) else {
            println!("{:<14} not laid", word.text);
            continue;
        };
        let (ctc_from, ctc_to) = (a as f64 * FRAME + piece_from, b as f64 * FRAME + piece_from);
        let off = [word.start - said_from, word.end - said_to, ctc_from - said_from, ctc_to - said_to].map(|s| s * 1000.0);
        for (i, off) in off.iter().enumerate() {
            sums[i] += off.abs();
            most[i] = most[i].max(off.abs());
        }
        within[0] += u32::from(off[2].abs() <= 40.0);
        within[1] += u32::from(off[3].abs() <= 40.0);
        counted += 1;
        println!("{:<14} {:7.2} {:7.2}   {:6.2} {:6.2} {:+5.0} {:+5.0}   {:6.2} {:6.2} {:+5.0} {:+5.0}", word.text, said_from, said_to, word.start, word.end, off[0], off[1], ctc_from, ctc_to, off[2], off[3]);
    }
    // A yardstick that is no model: where the voice begins after a clear silence (120 ms under a
    // low level, then two steps of 20 ms over a higher one). A word begins there; how far is the
    // nearest word start of each of the three from it.
    let loud: Vec<f32> = piece.chunks(320).map(|chunk| (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt()).collect();
    let onsets: Vec<f64> = (6..loud.len().saturating_sub(1)).filter(|&i| loud[i - 6..i].iter().all(|l| *l < 0.004) && loud[i] > 0.01 && loud[i + 1] > 0.01).map(|i| i as f64 * 0.02 + piece_from).collect();
    let starts: [Vec<f64>; 3] = [
        laid.iter().filter_map(|letters| letters.letters.iter().find_map(|letter| letter.start).map(|s| s + piece_from)).collect(),
        words.iter().map(|word| word.start).collect(),
        spans.iter().flatten().map(|(a, _)| *a as f64 * FRAME + piece_from).collect(),
    ];
    let mut onset_sums = [0.0f64; 3];
    let mut onset_most = [0.0f64; 3];
    println!("voice after silence at | nearest start: aligner, engine, ctc laid (ms off)");
    for onset in &onsets {
        let off = starts.clone().map(|starts| starts.iter().map(|start| (start - onset) * 1000.0).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(f64::NAN));
        for i in 0..3 {
            onset_sums[i] += off[i].abs();
            onset_most[i] = onset_most[i].max(off[i].abs());
        }
        println!("{onset:7.2} | {:+5.0} {:+5.0} {:+5.0}", off[0], off[1], off[2]);
    }
    let n = onsets.len().max(1) as f64;
    println!("{} onsets | aligner {:.0} ms on average (most {:.0}) | engine {:.0} (most {:.0}) | ctc laid {:.0} (most {:.0})", onsets.len(), onset_sums[0] / n, onset_most[0], onset_sums[1] / n, onset_most[1], onset_sums[2] / n, onset_most[2]);
    // What matters (user 2026-11-30: "bitan je rez tekstom"): every word of the range deleted in
    // the text, one at a time, with the times of each of the three, by the script's own rule (the
    // cut goes to the quiet within `reach` frames of 1/50 s). A cut is clean when the sound stops
    // on a quiet frame and starts again after one.
    let level: Vec<f32> = piece.chunks(320).map(|chunk| chunk.iter().fold(0.0f32, |most, s| most.max(s.abs()))).collect();
    let quiet_under = qnc_script::quiet_level(&level);
    let quiet = |frame: u64| level.get(frame as usize).is_none_or(|l| *l <= quiet_under);
    let frame_of = |seconds: f64| ((seconds - piece_from) * 50.0).round().max(0.0) as u64;
    let range = (0u64, level.len() as u64);
    let times: [Vec<Option<(f64, f64)>>; 3] = [
        laid.iter().map(|letters| Some((letters.letters.iter().find_map(|l| l.start)? + piece_from, letters.letters.iter().rev().find_map(|l| l.end)? + piece_from))).collect(),
        words.iter().map(|word| Some((word.start, word.end))).collect(),
        spans.iter().map(|span| span.map(|(a, b)| (a as f64 * FRAME + piece_from, b as f64 * FRAME + piece_from))).collect(),
    ];
    for reach in [4u64, 8, 12] {
        let mut line = format!("a word deleted, reach {reach} frames (1/50 s):");
        for (name, times) in ["aligner", "engine", "ctc laid"].iter().zip(&times) {
            let (mut clean, mut all) = (0, 0);
            for (a, b) in times.iter().flatten() {
                let (a, b) = (frame_of(*a), frame_of(*b).max(frame_of(*a) + 1));
                if a <= range.0 + 1 || b + 1 >= range.1 {
                    continue;
                }
                let settled = qnc_script::settled_on_quiet(&[(range.0, a), (b, range.1)], range, reach, quiet);
                all += 1;
                clean += u32::from(settled.len() == 2 && quiet(settled[0].1) && quiet(settled[1].0 - 1));
            }
            line.push_str(&format!(" {name} {clean} of {all} clean;"));
        }
        println!("{line}");
    }
    let mean = sums.map(|sum| sum / f64::from(counted.max(1)));
    println!(
        "{counted} words | engine: start off {:.0} ms on average (most {:.0}), end {:.0} (most {:.0}) | ctc laid: start {:.0} (most {:.0}), end {:.0} (most {:.0}); within 40 ms: start {} end {}",
        mean[0], most[0], mean[1], most[1], mean[2], most[2], mean[3], most[3], within[0], within[1]
    );
    Ok(())
}

/// The token file: a token and its id a line.
fn read_tokens(path: &std::path::Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path).map_err(err)?;
    Ok(text.lines().filter_map(|line| line.rsplit_once(' ')).map(|(token, _)| token.to_string()).collect())
}

/// A word as the model's pieces: the longest piece that fits, again and again (the word begins
/// with the piece mark). A sign the model has not is left out.
fn pieces(vocab: &[String], word: &str) -> Vec<usize> {
    let text: Vec<char> = format!("\u{2581}{word}").chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let found = (at + 1..=text.len()).rev().find_map(|end| {
            let piece: String = text[at..end].iter().collect();
            vocab.iter().position(|token| *token == piece).map(|id| (id, end))
        });
        match found {
            Some((id, end)) => {
                out.push(id);
                at = end;
            }
            None => at += 1,
        }
    }
    out
}

/// Lays the pieces (each with its word) on the frames: the frames `[from, to)` of every word.
fn lay(probs: &[&[f32]], blank: usize, path: &[(usize, usize)], words: usize) -> Option<Vec<Option<(usize, usize)>>> {
    // States: blank, piece, blank, piece, ..., blank.
    let count = path.len() * 2 + 1;
    let token = |s: usize| if s % 2 == 0 { blank } else { path[s / 2].0 };
    let time = probs.len();
    if time < path.len() || path.is_empty() {
        return None;
    }
    let worst = f32::NEG_INFINITY;
    let mut score = vec![worst; count];
    let mut back = vec![0u8; count * time];
    score[0] = probs[0][blank];
    score[1] = probs[0][token(1)];
    for t in 1..time {
        let mut next = vec![worst; count];
        for s in 0..count {
            let mut best = (score[s], 0u8);
            if s >= 1 && score[s - 1] > best.0 {
                best = (score[s - 1], 1);
            }
            if s >= 2 && s % 2 == 1 && token(s) != token(s - 2) && score[s - 2] > best.0 {
                best = (score[s - 2], 2);
            }
            if best.0 > worst {
                next[s] = best.0 + probs[t][token(s)];
                back[t * count + s] = best.1;
            }
        }
        score = next;
    }
    let mut s = if score[count - 1] >= score[count - 2] { count - 1 } else { count - 2 };
    if score[s] == worst {
        return None;
    }
    let mut spans: Vec<Option<(usize, usize)>> = vec![None; words];
    for t in (0..time).rev() {
        if s % 2 == 1 {
            let span = &mut spans[path[s / 2].1];
            *span = Some(span.map_or((t, t + 1), |(_, to)| (t, to)));
        }
        s -= usize::from(back[t * count + s]);
    }
    Some(spans)
}

/// NeMo's features: pre-emphasis 0.97, a Hann window of 25 ms every 10 ms, the power of 512
/// points, 80 Slaney mel bands to 8 kHz, the logarithm, every band to zero mean and unit
/// deviation. `[80, frames]`, band by band.
fn mel(samples: &[f32]) -> (Vec<f32>, usize) {
    let mut signal = vec![0.0f32; samples.len() + FFT];
    for (i, sample) in samples.iter().enumerate() {
        signal[i + FFT / 2] = sample - if i > 0 { 0.97 * samples[i - 1] } else { 0.0 };
    }
    let frames = samples.len() / HOP + 1;
    let pad = (FFT - WINDOW) / 2;
    let window: Vec<f32> = (0..FFT).map(|n| if n >= pad && n < pad + WINDOW { 0.5 - 0.5 * (2.0 * std::f32::consts::PI * (n - pad) as f32 / (WINDOW - 1) as f32).cos() } else { 0.0 }).collect();
    let table: Vec<(f32, f32)> = (0..FFT).map(|i| (2.0 * std::f32::consts::PI * i as f32 / FFT as f32).sin_cos()).collect();
    let bins = FFT / 2 + 1;
    let filters = mel_filters(bins);
    let mut out = vec![0.0f32; MELS * frames];
    let mut power = vec![0.0f32; bins];
    let mut frame = vec![0.0f32; FFT];
    for t in 0..frames {
        for n in 0..FFT {
            frame[n] = signal[t * HOP + n] * window[n];
        }
        for (k, power) in power.iter_mut().enumerate() {
            let (mut re, mut im) = (0.0f32, 0.0f32);
            for n in pad..pad + WINDOW {
                let (sin, cos) = table[(k * n) % FFT];
                re += frame[n] * cos;
                im -= frame[n] * sin;
            }
            *power = re * re + im * im;
        }
        for (m, filter) in filters.iter().enumerate() {
            let energy: f32 = filter.iter().map(|&(k, weight)| power[k] * weight).sum();
            out[m * frames + t] = (energy + 2f32.powi(-24)).ln();
        }
    }
    for band in out.chunks_mut(frames) {
        let mean = band.iter().sum::<f32>() / frames as f32;
        let deviation = (band.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (frames.max(2) - 1) as f32).sqrt() + 1e-5;
        for value in band {
            *value = (*value - mean) / deviation;
        }
    }
    (out, frames)
}

/// The 80 triangular Slaney mel filters over the bins of the spectrum: (bin, weight).
fn mel_filters(bins: usize) -> Vec<Vec<(usize, f32)>> {
    let to_mel = |f: f64| if f < 1000.0 { f * 3.0 / 200.0 } else { 15.0 + (f / 1000.0).ln() / (6.4f64.ln() / 27.0) };
    let to_hz = |m: f64| if m < 15.0 { m * 200.0 / 3.0 } else { 1000.0 * ((m - 15.0) * (6.4f64.ln() / 27.0)).exp() };
    let top = to_mel(8000.0);
    let edges: Vec<f64> = (0..MELS + 2).map(|i| to_hz(top * i as f64 / (MELS + 1) as f64)).collect();
    (0..MELS)
        .map(|m| {
            let (low, mid, high) = (edges[m], edges[m + 1], edges[m + 2]);
            let norm = 2.0 / (high - low);
            (0..bins)
                .filter_map(|k| {
                    let f = k as f64 * 16000.0 / FFT as f64;
                    let weight = ((f - low) / (mid - low)).min((high - f) / (high - mid));
                    (weight > 0.0).then(|| (k, (weight * norm) as f32))
                })
                .collect()
        })
        .collect()
}

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}
