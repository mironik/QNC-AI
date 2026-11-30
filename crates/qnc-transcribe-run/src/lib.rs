//! One transcription of a range of a clip (user 2026-10-26: asked for a clip's IN/OUT, or its
//! whole length, in Media Assist Audio AI; around a cut in the trim zoom). The project says
//! whether it transcribes, which camera channel carries the speech and the language; the AI
//! catalog of this host says the engine of each purpose. The sound of that channel is read
//! from the camera original on this machine (`qnc-sound-range`), brought to the 16 kHz the
//! contract takes, written into an empty temporary folder and given to the engine's program;
//! its words come back as frames of the clip. Nothing is written but that temporary WAV; no
//! probe.
//!
//! Two engines at once (user 2026-10-26: "the zoom does not stop the background
//! transcription, it transcribes on the processor; the background one slows down or pauses
//! when the user needs the resources"; Fast or Quality beside Transcribe). The trim zoom's
//! few seconds run now on the fast engine. A background range runs in pieces of 30 s on the
//! engine it was asked with; before each piece it waits while the player plays or the user
//! edits, and a piece the user interrupts that way is stopped and done again once the player
//! is idle.

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    time::Duration,
};

pub use qnc_ai_catalog::Quality;
use qnc_playback_activity::PlaybackLevel;
use qnc_still_locator::StillLocator;
use qnc_transcribe_jobs::{TranscribeRequest, Transcriber};
pub use qnc_transcript_db::{ClipTranscript, Line, Word};

pub const MODULE_ID: &str = "qnc.module.transcribe-run";
/// Seconds of one piece of a background range.
const PIECE_SECONDS: u64 = 30;
/// Seconds of sound before a piece that it is given again (user 2026-11-03: speech cut at the
/// end of a piece lost its words, the engine writes nothing for speech cut off).
const OVERLAP_SECONDS: usize = 2;
/// How often a waiting or running background piece looks at the player.
const LOOK_EVERY: Duration = Duration::from_millis(200);

/// What to transcribe: clip frames `[from, to)` of a clip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub clip_id: String,
    pub from: u64,
    pub to: u64,
}

/// How far a background transcription is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Progress {
    /// Its sound is being read.
    Reading,
    /// `seconds` of its `of` seconds of sound are transcribed; every line up to clip frame
    /// `until` is heard (what is there can be kept before the rest, audit 2026-11-08 #3).
    Heard { seconds: f64, of: f64, until: u64 },
}

/// When a transcription runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// Now, whatever the player does (the trim zoom's few seconds).
    Now,
    /// In pieces, each only while the player is idle.
    YieldToPlayer,
}

/// Transcribes `ask` of the project `locator` reads with the `quality` engine at `pace`,
/// handing every line to `on_line` as it is heard. A project that does not transcribe, a
/// missing engine or model, or a clip without its sound on this machine is an error.
pub fn transcribe(locator: &StillLocator, ask: &Ask, quality: Quality, pace: Pace, cancel: &AtomicBool, on_line: &mut dyn FnMut(&Line), on_progress: &mut dyn FnMut(Progress)) -> Result<ClipTranscript, String> {
    if ask.to <= ask.from {
        return Err(qnc_ui_text::text("transcribe.empty_range").into());
    }
    let settings = locator.settings();
    if !settings.ai_feature(qnc_ai_features::TRANSCRIPTION).map_err(|e| e.to_string())? {
        return Err(qnc_ui_text::text("transcribe.off_in_project").into());
    }
    // The fast pieces go to every fast engine of the computer: the graphics card's first, then the
    // processor's (user 2026-11-18: "grafička i procesor zajedno").
    // A language one engine hears alone (Croatian, user 2026-11-30) goes to it whatever is asked.
    let engines = qnc_ai_catalog::installed_transcribers_in(&settings.speech_language().map_err(|e| e.to_string())?, quality)?;
    let place = locator.locate_sound(&ask.clip_id)?;
    let job = Job {
        locator,
        engines: &engines,
        language: settings.speech_language().map_err(|e| e.to_string())?,
        channel: u16::try_from(settings.transcribe_channel().map_err(|e| e.to_string())?)
            .map_err(|_| qnc_ui_text::text("transcribe.no_channel").to_string())?,
        place: &place,
    };
    let (lines, language, made_by) = match pace {
        Pace::Now => job.piece(ask.from, ask.to, cancel, on_line)?,
        Pace::YieldToPlayer => {
            // A second of sound either side (user 2026-11-08: a statement transcribed again lost
            // its first word, "O je" for "Ovo je"): the engine hears the words at the edges whole;
            // only those whose middle is inside the range are kept.
            let padded = padded(ask, &place);
            if padded == *ask {
                background(&job, ask, cancel, on_line, on_progress)?
            } else {
                // The lines go out as they are heard, cut to the range: the queue keeps what is
                // heard after every piece (live 2026-11-12: a clip that went on from the middle
                // gave its lines only at its end, so the part it kept when it gave way again had
                // none of them and 56 s of the interview were lost).
                let mut cut = |line: &Line| {
                    for kept in qnc_transcript_db::lines_cut(std::slice::from_ref(line), ask.from, ask.to, true) {
                        on_line(&kept);
                    }
                };
                let (lines, language, made_by) = background(&job, &padded, cancel, &mut cut, on_progress)?;
                (qnc_transcript_db::lines_cut(&lines, ask.from, ask.to, true), language, made_by)
            }
        }
    };
    // A part nothing was heard in still names its engine (live 2026-11-19: with no name the fine
    // pass did not know it heard it and asked it again every half second).
    let made_by = if made_by.is_empty() { engines.first().map(engine_name).unwrap_or_default() } else { made_by };
    // The fine engine corrects the rough transcript of the part, it does not write over it (user
    // 2026-11-19: "wav2vec bi trebao zadržati Paraketovo poravnanje... ispraviti, a ne prepisati").
    let second = u64::from(place.fps.0 / place.fps.1.max(1)).max(1);
    let lines = if quality == Quality::Best { corrected_by_fine(locator, &ask.clip_id, ask.from, ask.to, second, lines) } else { lines };
    Ok(ClipTranscript {
        clip_id: ask.clip_id.clone(),
        from_frame: ask.from,
        to_frame: ask.to,
        language,
        // The program and the model of the engine that heard it (the last piece's, when the
        // pieces of a clip went to more than one).
        engine: made_by,
        lines,
        // The fine engine of the language: a later fast transcript never says over it.
        fine: quality == Quality::Best,
    })
}

/// The name a transcript of `engine` is kept under: its program and its model.
fn engine_name(engine: &qnc_ai_catalog::Transcriber) -> String {
    let model = engine.model.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    format!("{} {model}", engine.program)
}

/// `fine` (the lines the fine engine heard in frames `[from, to)`) written into the rough
/// transcript of that part already kept, when there is one: its sentences, capitals and
/// punctuation stay, its words are corrected; without one (or unread) `fine` as it is.
fn corrected_by_fine(locator: &StillLocator, clip_id: &str, from: u64, to: u64, second: u64, fine: Vec<Line>) -> Vec<Line> {
    let Ok(db) = qnc_db_broker::ProjectDbTarget::for_project(locator.reader(), locator.settings()) else { return fine };
    let Ok(kept) = qnc_transcript_db::read_clip(&db, clip_id) else { return fine };
    // What is kept there, Parakeet's or already corrected (a part heard again by the fine engine
    // keeps the punctuation the first correction kept; user 2026-11-22).
    let rough: Vec<Line> = kept.iter().flat_map(|transcript| qnc_transcript_db::lines_cut(&transcript.lines, from, to, true)).collect();
    if rough.is_empty() || fine.is_empty() {
        return fine;
    }
    qnc_transcript_db::without_echoes(&qnc_transcript_db::corrected(&qnc_transcript_db::without_echoes(&rough), &fine, second))
}

/// `ask` with a second of the clip either side (within the clip's saved frames; a range from the
/// start or to the end of the clip stays there).
fn padded(ask: &Ask, place: &qnc_still_locator::LocatedSound) -> Ask {
    let second = u64::from(place.fps.0 / place.fps.1.max(1)).max(1);
    let frames = place.media.streams.iter().find_map(|stream| match &stream.details {
        qnc_media_metadata::StreamDetails::Video(video) => video.exact_frame_count(),
        _ => None,
    });
    let to = match frames {
        Some(frames) => (ask.to + second).min(frames).max(ask.to),
        None => ask.to,
    };
    Ask { clip_id: ask.clip_id.clone(), from: ask.from.saturating_sub(second), to }
}

/// A background range: its sound read once from the start of the media (sound only where the
/// media allows) and, while it is read, given to the engine in pieces cut at quiet places
/// (user 2026-10-27: a clip of 3:24 waited about 35 s for its whole sound before the first
/// word). Reading and hearing each run only while the player is idle. A piece the user stops
/// by taking the player is done again alone once idle; the pieces done before it stay (user
/// 2026-10-26: "an interruption must not throw the work away"). A program that ended in a
/// piece is started again for it once.
fn background(job: &Job, ask: &Ask, cancel: &AtomicBool, on_line: &mut dyn FnMut(&Line), on_progress: &mut dyn FnMut(Progress)) -> Result<(Vec<Line>, String, String), String> {
    on_progress(Progress::Reading);
    let busy = player_busy(job.locator);
    let (_, _, _, rate) = job.place.channel(job.channel).ok_or_else(|| qnc_ui_text::text("transcribe.no_channel").to_string())?;
    let total = ask.to.saturating_sub(ask.from) as f64 * f64::from(job.place.fps.1) / f64::from(job.place.fps.0.max(1));
    let read = Mutex::new(Read::default());
    let quit = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| read_sound(job, ask, &*busy, &quit, &read));
        // The reader stops with this run, however it ends.
        let _stop_reading = Quit(&quit);
        hear_while_read(job, ask, (&*busy, cancel), (&read, rate as usize, total), on_line, on_progress)
    })
}

/// The sound read so far and how the read ended.
#[derive(Default)]
struct Read {
    samples: Vec<f32>,
    /// The media seconds of the first sample.
    start: Option<f64>,
    done: bool,
    error: Option<String>,
}

struct Quit<'a>(&'a AtomicBool);

impl Drop for Quit<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn lock(read: &Mutex<Read>) -> std::sync::MutexGuard<'_, Read> {
    read.lock().unwrap_or_else(|e| e.into_inner())
}

/// Reads the range's sound into `read` while the player is idle; a read the player stops goes
/// on from the frames it already has.
fn read_sound(job: &Job, ask: &Ask, busy: &(dyn Fn() -> PlaybackLevel + Send + Sync), quit: &AtomicBool, read: &Mutex<Read>) {
    let mut frames = 0u64;
    let outcome = loop {
        if wait_idle(busy, quit).is_err() {
            break Ok(());
        }
        let (made, stopped) = while_idle(busy, quit, |stop| {
            qnc_sound_range::stream_from_start(job.place, job.channel, ask.from + frames, ask.to, stop, &mut |samples, covered, at| {
                let mut read = lock(read);
                read.start.get_or_insert(at);
                read.samples.extend_from_slice(samples);
                frames += covered;
            })
        });
        match made {
            Ok(true) => break Ok(()),
            Ok(false) | Err(_) if stopped => log(&format!("transcribe background read {} yields to the player", ask.clip_id)),
            Ok(false) => break Ok(()),
            Err(error) => break Err(error),
        }
    };
    let mut read = lock(read);
    read.done = true;
    read.error = outcome.err();
}

/// Gives the sound to the engine as it is read: a piece once 35 s of sound beyond it are in
/// (it is cut at the quietest place of its last seconds), the rest once the read is done. Only
/// the sound over the clip's floor goes to the engine (user 2026-10-26: "sound under some level
/// is skipped, not analysed"): 6 dB over the lowest noise met so far in the clip, never higher
/// than -42 dBFS (user 2026-11-03: the floor follows the clip, a quiet interview lost 43 % of
/// its speech under a fixed -42).
fn hear_while_read(
    job: &Job,
    ask: &Ask,
    (busy, cancel): (&(dyn Fn() -> PlaybackLevel + Send + Sync), &AtomicBool),
    (read, rate, total): (&Mutex<Read>, usize, f64),
    on_line: &mut dyn FnMut(&Line),
    on_progress: &mut dyn FnMut(Progress),
) -> Result<(Vec<Line>, String, String), String> {
    let window = (PIECE_SECONDS as usize + 5) * rate;
    let (mut processed, mut heard_seconds) = (0usize, 0.0f64);
    let (mut noise, mut floor) = (f32::INFINITY, qnc_transcribe_jobs::FLOOR_CEILING_DBFS);
    let mut vad = speech_finder()?;
    // Where the time goes, for the log (live 2026-10-27: "the speed is broken").
    let (started, mut engine_time, mut waited) = (std::time::Instant::now(), Duration::ZERO, Duration::ZERO);
    let mut read_took = None;
    let (mut lines, mut language, mut made_by) = (Vec::new(), String::new(), String::new());
    loop {
        let next = {
            let read = lock(read);
            if let Some(error) = &read.error {
                return Err(error.clone());
            }
            let available = read.samples.len() - processed;
            if read.done && read_took.is_none() {
                read_took = Some(started.elapsed());
            }
            match read.start {
                Some(start) if read.done || available >= window => {
                    // One window at a time also once the whole sound is read (audit 2026-11-29 A-K1:
                    // the rest of the clip went as one block, so no part was kept and no shorter
                    // clip let through after the first half minute, and the whole rest was copied).
                    let end = (processed + window).min(read.samples.len());
                    let last = read.done && end == read.samples.len();
                    let lead_from = processed.saturating_sub(OVERLAP_SECONDS * rate);
                    Some((read.samples[lead_from..end].to_vec(), processed - lead_from, start, last))
                }
                _ if read.done => break,
                _ => None,
            }
        };
        let Some((with_lead, lead, start, last)) = next else {
            if cancel.load(Ordering::Relaxed) {
                return Err(qnc_ui_text::text("transcribe.cancelled").into());
            }
            std::thread::sleep(Duration::from_millis(100));
            waited += Duration::from_millis(100);
            continue;
        };
        let block = &with_lead[lead..];
        let block = match last {
            true => block,
            false => &block[..qnc_transcribe_jobs::quiet_pieces(&block, rate, PIECE_SECONDS as usize)[0].end],
        };
        let block_start = start + processed as f64 / rate as f64;
        // Where speech is: Silero VAD when this host's AI catalog names it (user 2026-11-25), else
        // the sound over the clip's floor.
        let spans = match &mut vad {
            Some(vad) => speech_spans(vad, block, rate)?,
            None => {
                if let Some(block_noise) = qnc_transcribe_jobs::noise_dbfs(block, rate) {
                    noise = noise.min(block_noise);
                    floor = qnc_transcribe_jobs::clip_floor_dbfs(noise);
                }
                qnc_transcribe_jobs::loud_spans(block, rate, floor)
            }
        };
        for span in spans {
            for piece in qnc_transcribe_jobs::quiet_pieces(&block[span.clone()], rate, PIECE_SECONDS as usize) {
                let range = span.start + piece.start..span.start + piece.end;
                // Each piece starts two seconds earlier, so the words a cut took from the piece
                // before are heard again; the words already written are dropped.
                let early = (OVERLAP_SECONDS * rate).min(lead + range.start);
                let samples = qnc_transcribe_jobs::to_whisper_rate(&with_lead[lead + range.start - early..lead + range.end], rate as u32)?;
                let piece_start = block_start + (range.start as f64 - early as f64) / rate as f64;
                let heard_at = std::time::Instant::now();
                let (heard, piece_language, by) = hear(job, ask, (busy, cancel), &samples, piece_start)?;
                let (until, last) = kept_until(&lines);
                let heard = after_kept(heard, (until, &last));
                engine_time += heard_at.elapsed();
                for line in &heard {
                    on_line(line);
                }
                lines.extend(heard);
                if language.is_empty() {
                    language = piece_language;
                }
                made_by = by;
                heard_seconds += range.len() as f64 / rate as f64;
            }
        }
        processed += block.len();
        let seconds = (processed as f64 / rate as f64).min(total);
        let frames = (seconds * f64::from(job.place.fps.0) / f64::from(job.place.fps.1.max(1))).round() as u64;
        let until = lines.iter().map(|line: &Line| line.to).max().unwrap_or(0).max(ask.from + frames).min(ask.to);
        on_progress(Progress::Heard { seconds, of: total, until });
        if last {
            break;
        }
    }
    let gate = match vad {
        Some(_) => "of speech (Silero VAD)".to_string(),
        None => format!("over {floor:.1} dBFS (noise {noise:.1})"),
    };
    log(&format!(
        "transcribe background {} {:.1}s of {:.1}s {gate}; read {:.1}s, engine {:.1}s, waited for the read {:.1}s, all {:.1}s",
        ask.clip_id,
        heard_seconds,
        total,
        read_took.unwrap_or_else(|| started.elapsed()).as_secs_f64(),
        engine_time.as_secs_f64(),
        waited.as_secs_f64(),
        started.elapsed().as_secs_f64()
    ));
    // A clip with no sound over the floor gave the engine nothing: no words, in the language
    // the project asked for (live 2026-10-27: seven such clips failed for an empty language).
    if language.is_empty() {
        language = job.language.clone();
    }
    Ok((lines, language, made_by))
}

/// The speech finder of this host (its AI catalog names Silero VAD), loaded for one clip; none
/// when the catalog names none. A model named but not here is an error, not the floor.
fn speech_finder() -> Result<Option<qnc_speech_vad::SpeechVad>, String> {
    match qnc_ai_catalog::installed_vad()? {
        Some(model) => Ok(Some(qnc_speech_vad::SpeechVad::load(&model, &qnc_speech_vad::runtime_beside_program()?)?)),
        None => Ok(None),
    }
}

/// The spans of speech in `block` (`rate` Hz), in its samples.
fn speech_spans(vad: &mut qnc_speech_vad::SpeechVad, block: &[f32], rate: usize) -> Result<Vec<std::ops::Range<usize>>, String> {
    let heard = qnc_transcribe_jobs::to_whisper_rate(block, rate as u32)?;
    let back = |at: usize| (at as u64 * rate as u64 / qnc_speech_vad::RATE as u64) as usize;
    Ok(vad.speech(&heard)?.into_iter().map(|span| back(span.start).min(block.len())..back(span.end).min(block.len())).filter(|span| !span.is_empty()).collect())
}

/// One piece (16 kHz, from `start` media seconds) through the engine while the player is idle.
fn hear(job: &Job, ask: &Ask, (busy, cancel): (&(dyn Fn() -> PlaybackLevel + Send + Sync), &AtomicBool), samples: &[f32], start: f64) -> Result<(Vec<Line>, String, String), String> {
    let mut ended_once = false;
    loop {
        wait_idle(busy, cancel)?;
        let (made, stopped) = while_idle(busy, cancel, |stop| job.transcribe(samples, start, (ask.from, ask.to), stop, &mut |_| {}));
        if cancel.load(Ordering::Relaxed) {
            return Err(qnc_ui_text::text("transcribe.cancelled").into());
        }
        match made {
            Ok(made) => {
                HEARD_MS.fetch_add((samples.len() as u64 * 1000) / qnc_transcribe_jobs::WHISPER_RATE as u64, Ordering::Relaxed);
                return Ok(made);
            }
            Err(_) if stopped => log(&format!("transcribe background {} {:.1}s yields to the player", ask.clip_id, start)),
            Err(error) if !ended_once => {
                log(&format!("transcribe background {} {:.1}s: {error}; once again", ask.clip_id, start));
                for engine in job.engines {
                    forget_transcriber(&engine.program);
                }
                ended_once = true;
            }
            Err(error) => return Err(error),
        }
    }
}

/// Frames after the last written word within which the same word is that word heard again.
const ECHO_FRAMES: u64 = 25;

/// Where the last word written so far ends (clip frame) and its text.
fn kept_until(lines: &[Line]) -> (u64, String) {
    let last = lines.iter().flat_map(|line| line.words.iter()).max_by_key(|w| w.to);
    let until = lines.iter().flat_map(|line| line.words.iter().map(|w| w.to).chain([line.to])).max().unwrap_or(0);
    (until, last.map(|w| w.text.clone()).unwrap_or_default())
}

/// One word, its case and punctuation aside.
fn same_word(a: &str, b: &str) -> bool {
    let bare = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let a = bare(a);
    !a.is_empty() && a == bare(b)
}

/// The lines of a piece heard from earlier than its own start, without the words already
/// written: a word is new when it starts at or after the end of the last written word (one
/// frame of the engine's timing given), except that the first such word is dropped when it is
/// the last written word again within half a second (live 2026-11-03: "di sam i i mi" at the
/// edge of a piece, the engine timed the word heard twice five frames apart). A line keeps its
/// text when all its words are new; one cut in two is written again from the words left.
fn after_kept(lines: Vec<Line>, (until, last): (u64, &str)) -> Vec<Line> {
    let mut first = true;
    let mut new = |from: u64, text: &str| {
        if from + 1 < until {
            return false;
        }
        let echo = std::mem::take(&mut first) && from < until + ECHO_FRAMES && same_word(text, last);
        !echo
    };
    lines
        .into_iter()
        .filter_map(|line| {
            if line.words.is_empty() {
                let text = line.text.clone();
                return new(line.from, &text).then_some(line);
            }
            let keep: Vec<bool> = line.words.iter().map(|w| new(w.from, &w.text)).collect();
            if keep.iter().all(|k| *k) {
                return Some(line);
            }
            let words: Vec<Word> = line.words.into_iter().zip(keep).filter_map(|(w, k)| k.then_some(w)).collect();
            let (first, last) = (words.first()?, words.last()?);
            Some(Line { from: first.from, to: last.to.max(first.from), text: words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "), words })
        })
        .collect()
}

#[cfg(test)]
mod overlap_tests {
    use super::*;

    fn word(from: u64, to: u64, text: &str) -> Word {
        Word { from, to, text: text.into() }
    }

    fn line(words: Vec<Word>) -> Line {
        let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
        Line { from: words[0].from, to: words[words.len() - 1].to, text, words }
    }

    #[test]
    fn a_piece_heard_again_from_earlier_writes_only_the_words_the_cut_took() {
        // The piece before ended mid-sentence: the engine wrote "meni je" and lost "žao".
        let written = vec![line(vec![word(100, 110, "meni"), word(110, 118, "je")])];
        // The next piece, two seconds earlier, heard the whole sentence again.
        let again = vec![
            line(vec![word(100, 111, "meni"), word(111, 118, "je"), word(120, 128, "žao")]),
            line(vec![word(140, 150, "otišao.")]),
        ];
        let (until, last) = kept_until(&written);
        let kept = after_kept(again, (until, &last));
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].text, "žao");
        assert_eq!((kept[0].from, kept[0].to), (120, 128));
        assert_eq!(kept[1].text, "otišao.", "a line all new keeps its text");
        assert!(after_kept(vec![line(vec![word(100, 110, "meni")])], (118, "je")).is_empty(), "a word written once is not written twice");
        assert_eq!(after_kept(vec![line(vec![word(5, 9, "prvi")])], (0, "")).len(), 1, "the first piece keeps everything");
    }

    #[test]
    fn the_last_word_heard_again_a_little_later_is_not_written_twice() {
        // Mironik 3608 at 168 s: "di sam i" written, the next piece heard "i" five frames later.
        let written = vec![line(vec![word(8364, 8368, "di"), word(8372, 8376, "sam"), word(8380, 8388, "i")])];
        let (until, last) = kept_until(&written);
        let again = vec![line(vec![word(8393, 8397, "i"), word(8397, 8401, "mi"), word(8417, 8421, "više")])];
        assert_eq!(after_kept(again, (until, &last))[0].text, "mi više");
        // A word said twice inside one piece stays twice ("ne, ne,").
        let said = vec![line(vec![word(9000, 9006, "ne,"), word(9010, 9016, "ne,")])];
        assert_eq!(after_kept(said, (until, &last))[0].text, "ne, ne,");
        // The same word said again later is a new word.
        let later = vec![line(vec![word(8388 + 40, 8388 + 44, "i")])];
        assert_eq!(after_kept(later, (until, &last)).len(), 1);
    }
}

/// Runs `work` with a stop flag set when the job is cancelled or the user takes the player;
/// its result and whether the player (playing) stopped it.
fn while_idle<T>(busy: &(dyn Fn() -> PlaybackLevel + Send + Sync), cancel: &AtomicBool, work: impl FnOnce(&AtomicBool) -> T) -> (T, bool) {
    let (stop, done, by_player) = (AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false));
    let made = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                if cancel.load(Ordering::Relaxed) {
                    stop.store(true, Ordering::Relaxed);
                    return;
                }
                if busy() == PlaybackLevel::Playing {
                    by_player.store(true, Ordering::Relaxed);
                    stop.store(true, Ordering::Relaxed);
                    return;
                }
                std::thread::sleep(LOOK_EVERY);
            }
        });
        let made = work(&stop);
        done.store(true, Ordering::Relaxed);
        made
    });
    (made, by_player.load(Ordering::Relaxed))
}

/// Waits while the player plays; while the user edits the transcription runs below the
/// player's priority (user 2026-10-26: waiting for every touch made it not worth it).
fn wait_idle(busy: &(dyn Fn() -> PlaybackLevel + Send + Sync), cancel: &AtomicBool) -> Result<(), String> {
    while busy() == PlaybackLevel::Playing {
        if cancel.load(Ordering::Relaxed) {
            return Err(qnc_ui_text::text("transcribe.cancelled").into());
        }
        std::thread::sleep(LOOK_EVERY);
    }
    Ok(())
}

/// The player's work in this project, as the previews report it to the project database; held
/// by the conductor of this process ([`hold`]) counts as playing.
fn player_busy(locator: &StillLocator) -> Arc<dyn Fn() -> PlaybackLevel + Send + Sync> {
    let level = match qnc_content_store::ContentTarget::for_project(locator.reader(), locator.settings()) {
        Ok(target) => qnc_playback_activity::playback_level(target),
        Err(_) => Arc::new(|| PlaybackLevel::Idle) as Arc<dyn Fn() -> PlaybackLevel + Send + Sync>,
    };
    Arc::new(move || if HELD.load(Ordering::Relaxed) { PlaybackLevel::Playing } else { level() })
}

/// Speech heard by every background transcription of this process so far, in milliseconds (the
/// conductor's measure of the transcription, user 2026-11-17).
static HEARD_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The background transcription of this process waits while this is set (the conductor gave it
/// no place); the zoom's does not.
static HELD: AtomicBool = AtomicBool::new(false);

/// Seconds of speech the background transcription of this process has heard so far.
pub fn heard_seconds() -> f64 {
    HEARD_MS.load(Ordering::Relaxed) as f64 / 1000.0
}

/// Holds (true) or lets go (false) the background transcription of this process.
pub fn hold(held: bool) {
    HELD.store(held, Ordering::Relaxed);
}

/// How many transcription programs of this process may hear at once (the conductor's places;
/// 2026-11-17 measure: three programs of two threads hear 15.2 s of speech a second, one of four
/// 10.6). A process that never sets it is not limited.
static PLACES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
/// How many are hearing now.
static HEARING: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

/// At most `places` programs hear at once from now on (none: held, as [`hold`]).
pub fn set_places(places: usize) {
    PLACES.store(places, Ordering::Relaxed);
    hold(places == 0);
}

/// One program hearing: taken while fewer than the places hear (it waits otherwise), given back
/// when dropped.
struct Hearing;

impl Hearing {
    fn take(cancel: &AtomicBool) -> Result<Self, String> {
        loop {
            {
                let mut hearing = HEARING.lock().unwrap_or_else(|e| e.into_inner());
                if *hearing < PLACES.load(Ordering::Relaxed).max(1) {
                    *hearing += 1;
                    return Ok(Self);
                }
            }
            if cancel.load(Ordering::Relaxed) {
                return Err(qnc_ui_text::text("transcribe.cancelled").into());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}

impl Drop for Hearing {
    fn drop(&mut self) {
        let mut hearing = HEARING.lock().unwrap_or_else(|e| e.into_inner());
        *hearing = hearing.saturating_sub(1);
    }
}

struct Job<'a> {
    locator: &'a StillLocator,
    /// The engines that may hear a piece, the first that has a program free takes it.
    engines: &'a [qnc_ai_catalog::Transcriber],
    language: String,
    channel: u16,
    place: &'a qnc_still_locator::LocatedSound,
}

impl Job<'_> {
    /// Clip frames `[from, to)` now: read where they are and transcribed.
    fn piece(&self, from: u64, to: u64, cancel: &AtomicBool, on_line: &mut dyn FnMut(&Line)) -> Result<(Vec<Line>, String, String), String> {
        let sound = qnc_sound_range::read_quick(self.place, self.channel, from, to, cancel)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(qnc_ui_text::text("transcribe.cancelled").into());
        }
        let samples = qnc_transcribe_jobs::to_whisper_rate(&sound.samples, sound.rate)?;
        self.transcribe(&samples, sound.from_seconds, (from, to), cancel, on_line)
    }

    /// `samples` (16 kHz, from `start` seconds of the media) through the engine: its lines as
    /// clip frames within `range`, the language and the program.
    fn transcribe(&self, samples: &[f32], start: f64, range: (u64, u64), cancel: &AtomicBool, on_line: &mut dyn FnMut(&Line)) -> Result<(Vec<Line>, String, String), String> {
        let place = self.place;
        // Seconds of the WAV as clip frames: the WAV starts at `start`.
        let fps = f64::from(place.fps.0) / f64::from(place.fps.1.max(1));
        let frame = |seconds: f64| {
            let at = ((start + seconds - place.frame_zero_seconds) * fps).round().max(0.0) as u64;
            at.clamp(range.0, range.1)
        };
        let to_line = |segment: &qnc_transcribe_jobs::Segment| Line {
            from: frame(segment.start),
            to: frame(segment.end),
            text: segment.text.clone(),
            words: segment
                .words
                .iter()
                .map(|word| Word { from: frame(word.start), to: frame(word.end).max(frame(word.start)), text: word.text.clone() })
                .collect(),
        };
        let transcript = run_engine(self.engines, &self.language, samples, cancel, &mut |segment| on_line(&to_line(segment)))?;
        Ok((transcript.segments.iter().map(to_line).collect(), transcript.language, transcript.engine))
    }
}

/// `samples` (16 kHz) through `engine`: the sound itself goes to its program, which finds the
/// engine's model where it runs (contract version 2).
fn run_engine(engines: &[qnc_ai_catalog::Transcriber], language: &str, samples: &[f32], cancel: &AtomicBool, on_segment: &mut dyn FnMut(&qnc_transcribe_jobs::Segment)) -> Result<qnc_transcribe_jobs::Transcript, String> {
    // The engine hears the sound at the level of speech (user 2026-11-03).
    let heard = qnc_transcribe_jobs::at_speech_level(samples, qnc_transcribe_jobs::WHISPER_RATE as usize);
    let _hearing = Hearing::take(cancel)?;
    let (engine, program, fresh) = transcriber(engines)?;
    let job = TranscribeRequest::new(&engine.id, &heard, language)?;
    let began = std::time::Instant::now();
    let mut transcript = program.transcribe(&job, cancel, on_segment)?;
    let seconds = samples.len() as f64 / f64::from(qnc_transcribe_jobs::WHISPER_RATE);
    // A program's first job loads (and on the card prepares) its model: not its speed.
    if !fresh {
        speeds::heard(&engine.id, seconds, began.elapsed().as_secs_f64());
    }
    log(&format!("transcribe engine={} heard={seconds:.1}s ms={} fresh={fresh}", engine.id, began.elapsed().as_millis()));
    let model = engine.model.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    transcript.engine = format!("{} {model}", transcript.engine);
    Ok(transcript)
}

/// How many seconds of the first channel are heard to know whether a clip is a statement.
const PROBE_SECONDS: usize = 15;
/// A clip this long or shorter is heard whole at once.
const WHOLE_SECONDS: usize = 20;
/// The share of the probe its words must cover for the clip to be a statement (the same as the
/// rule that keeps statements from the AI shots, user 2026-11-12).
pub const STATEMENT_SHARE: f32 = 0.3;

/// Whether the clip `clip_id` is a statement and, when it is, its transcript (user 2026-11-19:
/// "prijepisi samo izjava s prvim kanalom"; the sound the wave read, so the medium is not read
/// again). `samples`: its first camera channel at 16 kHz from the medium's start. The loudest
/// `PROBE_SECONDS` are heard by the fast engine; when their words cover `STATEMENT_SHARE` of
/// them the whole clip is heard and its transcript returned (rough, never over a fine one);
/// otherwise none. With the clip's frames the samples cover.
pub fn hear_statement(locator: &StillLocator, clip_id: &str, samples: &[f32], cancel: &AtomicBool) -> Result<(Option<ClipTranscript>, u64), String> {
    let settings = locator.settings();
    if !settings.ai_feature(qnc_ai_features::TRANSCRIPTION).map_err(|e| e.to_string())? {
        return Err(qnc_ui_text::text("transcribe.off_in_project").into());
    }
    let place = locator.locate_sound(clip_id)?;
    let engines = qnc_ai_catalog::installed_fast_transcribers()?;
    let job = Job {
        locator,
        engines: &engines,
        language: settings.speech_language().map_err(|e| e.to_string())?,
        channel: 0,
        place: &place,
    };
    let rate = qnc_transcribe_jobs::WHISPER_RATE as usize;
    let fps = f64::from(place.fps.0) / f64::from(place.fps.1.max(1));
    let frame_of = |sample: usize| (sample as f64 / rate as f64 * fps).round() as u64;
    let end = frame_of(samples.len());
    let start = place.seconds_of(0.0);
    let whole = |job: &Job| -> Result<ClipTranscript, String> {
        let (lines, language, engine) = job.transcribe(samples, start, (0, end), cancel, &mut |_| {})?;
        Ok(ClipTranscript { clip_id: clip_id.to_string(), from_frame: 0, to_frame: end, language, engine, lines, fine: false })
    };
    if samples.len() <= WHOLE_SECONDS * rate {
        let transcript = whole(&job)?;
        return Ok(((spoken(&transcript.lines, 0, end) >= STATEMENT_SHARE).then_some(transcript), end));
    }
    // The loudest window: the statement, when there is one, is where the voice is.
    let window = PROBE_SECONDS * rate;
    let tenth = rate / 10;
    let energy: Vec<f64> = samples.chunks(tenth).map(|chunk| chunk.iter().map(|s| f64::from(*s) * f64::from(*s)).sum()).collect();
    let span = window / tenth;
    let mut best = (0usize, f64::MIN);
    let mut sum: f64 = energy.iter().take(span).sum();
    for first in 0..=energy.len().saturating_sub(span) {
        if first > 0 {
            sum += energy.get(first + span - 1).copied().unwrap_or_default() - energy[first - 1];
        }
        if sum > best.1 {
            best = (first, sum);
        }
    }
    let from = best.0 * tenth;
    let to = (from + window).min(samples.len());
    let (from_frame, to_frame) = (frame_of(from), frame_of(to));
    let (lines, _, _) = job.transcribe(&samples[from..to], place.seconds_of(from_frame as f64), (from_frame, to_frame), cancel, &mut |_| {})?;
    let share = spoken(&lines, from_frame, to_frame);
    log(&format!("transcribe statement {clip_id} probe {from_frame}..{to_frame} share={share:.2}"));
    if share < STATEMENT_SHARE {
        return Ok((None, end));
    }
    whole(&job).map(|transcript| (Some(transcript), end))
}

/// The share of clip frames `[from, to)` the words of `lines` cover.
fn spoken(lines: &[Line], from: u64, to: u64) -> f32 {
    if to <= from {
        return 0.0;
    }
    let mut spans: Vec<(u64, u64)> = lines.iter().flat_map(|line| line.words.iter()).map(|word| (word.from.max(from), word.to.min(to))).filter(|(a, b)| a < b).collect();
    spans.sort_unstable();
    let (mut covered, mut until) = (0u64, from);
    for (a, b) in spans {
        let a = a.max(until);
        if b > a {
            covered += b - a;
            until = b;
        }
    }
    covered as f32 / (to - from) as f32
}

/// What the Best engine of this computer hears in `samples` (16 kHz) that are not of a clip: a
/// take of the voice-over (user 2026-11-08). Its words are seconds of `samples`.
pub fn hear_samples(samples: &[f32], language: &str, cancel: &AtomicBool) -> Result<qnc_transcribe_jobs::Transcript, String> {
    hear_samples_with(Quality::Best, samples, language, cancel)
}

/// `samples` heard by the engine of `quality` (the first of the fast ones for `Fast`).
pub fn hear_samples_with(quality: Quality, samples: &[f32], language: &str, cancel: &AtomicBool) -> Result<qnc_transcribe_jobs::Transcript, String> {
    let engine = qnc_ai_catalog::installed_transcribers_in(language, quality)?.into_iter().next().ok_or("no transcription engine")?;
    run_engine(std::slice::from_ref(&engine), language, samples, cancel, &mut |_| {}).inspect_err(|_| forget_transcriber(&engine.program))
}

fn kept() -> std::sync::MutexGuard<'static, HashMap<String, Vec<Arc<Transcriber>>>> {
    static KEPT: OnceLock<Mutex<HashMap<String, Vec<Arc<Transcriber>>>>> = OnceLock::new();
    KEPT.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// A program that ended is started again for the next job.
fn forget_transcriber(program: &str) {
    kept().remove(program);
}

/// A transcription program named `program` in this process, kept between jobs so its model
/// stays loaded: one no job uses now, else a new one while there are fewer than `most` (user
/// 2026-11-17: "AI prijepis mora biti najbrži": several clips at the same time), else the first
/// (its job waits for it). The zoom's job takes one of them too.
/// With several engines (the graphics card's and the processor's) the fastest as measured in
/// this process that has a program free, or room for one more, takes the piece; an engine not
/// measured yet is tried first, so it is measured (audit 2026-11-18: with one place the card,
/// first in the catalog but held back by a full processor, heard every piece at 0.8x while a
/// processor's program would have heard it at 3x). Whether the program is new (its first job
/// loads its model).
fn transcriber(engines: &[qnc_ai_catalog::Transcriber]) -> Result<(&qnc_ai_catalog::Transcriber, Arc<Transcriber>, bool), String> {
    let first = engines.first().ok_or("no transcription engine")?;
    let mut order: Vec<&qnc_ai_catalog::Transcriber> = engines.iter().collect();
    order.sort_by(|a, b| speeds::of(&b.id).unwrap_or(f64::INFINITY).total_cmp(&speeds::of(&a.id).unwrap_or(f64::INFINITY)));
    let mut kept = kept();
    for engine in order {
        let running = kept.entry(engine.program.clone()).or_default();
        // Only the list holds a program no job uses.
        if let Some(free) = running.iter().find(|one| Arc::strong_count(one) == 1) {
            return Ok((engine, free.clone(), false));
        }
        if running.len() < (engine.parallel as usize).max(1) {
            let made = Arc::new(Transcriber::beside_application(&engine.program)?);
            running.push(made.clone());
            return Ok((engine, made, true));
        }
    }
    let running = kept.entry(first.program.clone()).or_default();
    Ok((first, running[0].clone(), false))
}

/// How fast each engine hears in this process (seconds of speech a second), followed as it goes.
mod speeds {
    use std::collections::HashMap;
    use std::sync::Mutex;

    static SPEEDS: Mutex<Option<HashMap<String, f64>>> = Mutex::new(None);
    /// How much a new piece weighs against what was measured before.
    const NEW: f64 = 0.3;

    pub(super) fn heard(engine: &str, seconds: f64, took: f64) {
        if took <= 0.0 || seconds <= 0.0 {
            return;
        }
        let speed = seconds / took;
        let mut speeds = SPEEDS.lock().unwrap_or_else(|e| e.into_inner());
        let speeds = speeds.get_or_insert_with(HashMap::new);
        let kept = speeds.entry(engine.to_string()).or_insert(speed);
        *kept = *kept * (1.0 - NEW) + speed * NEW;
    }

    pub(super) fn of(engine: &str) -> Option<f64> {
        SPEEDS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|speeds| speeds.get(engine).copied())
    }
}

fn log(line: &str) {
    if qnc_dev_diagnostics::player_diagnostics_enabled() {
        qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line.to_string());
    }
}
