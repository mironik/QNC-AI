//! The rough lines (Parakeet's: sentences, capitals, punctuation) corrected word by word by the
//! fine ones (the Croatian model's: better words, lower case, no punctuation) of the same part
//! (user 2026-11-19: "wav2vec bi trebao zadržati Paraketovo poravnanje, razmake... on bi trebao
//! ispraviti, a ne prepisati"; 2026-11-22: "zadržati paraketovu interpunkciju, a wav2vec dorađuje
//! overwrite riječ o riječ").
//!
//! The two lists of words are aligned as a whole, by their text and their time, not each fine
//! word by the time it falls in: by time alone a fine word said a little earlier went to the
//! rough word before it while its own rough word stayed, so the word was there twice ("A bit
//! Bit će", "Pa Pa"). A rough word aligned with a fine one is overwritten by it, written as the
//! rough one is (its capital, its punctuation, its frames); a rough word the fine engine did not
//! hear stays; a fine word no rough word has goes into the line it falls in, in its time. The
//! rough lines and their order stay.
//!
//! Three things the fine engine writes are not corrections (user 2026-11-30, a statement whose
//! text read "sedam tisuća 7440 četrdeset", "o isporukuplaniramo", "dvije 2027."):
//! - a number in digits for a number the rough engine spelled in several words: one token over
//!   the time of several words, it overwrote one of them and left the others. The spelled words
//!   stay (each has its own time, which a cut by words needs). Digits for one rough word (the
//!   words beside it heard by both engines) still correct it;
//! - two words run together ("isporukuplaniramo") over one of them: the rough word stays;
//! - a word it adds inside the time of the word before it ("za" + "sada" for "zasada"): the two
//!   share that time, no word of a line lies inside another.

use crate::{Line, Word};

/// A rough word and a fine one further apart than this (in seconds, between their middles) are
/// never the same word.
const FARTHEST_SECONDS: f64 = 1.5;

/// The cost of a word only one engine heard; two such cost more than one word heard differently
/// at the same time, so "jedna," and "1969." said together are one word corrected.
const ALONE: f64 = 0.9;

/// The `rough` lines with their words overwritten by the `fine` ones of the same part. `second`
/// is a second in clip frames (the time two words may be apart and still be one).
pub fn corrected(rough: &[Line], fine: &[Line], second: u64) -> Vec<Line> {
    let mut fine_words: Vec<Word> = fine.iter().flat_map(|line| line.words.iter()).flat_map(split_glued).collect();
    fine_words.sort_by_key(|word| word.from);
    let rough_words: Vec<(usize, usize)> = rough.iter().enumerate().flat_map(|(l, line)| (0..line.words.len()).map(move |w| (l, w))).collect();
    let pairs = align(&rough_words.iter().map(|&(l, w)| &rough[l].words[w]).collect::<Vec<_>>(), &fine_words, second.max(1));
    let mut lines: Vec<Line> = rough.iter().map(|line| Line { from: line.from, to: line.to, text: String::new(), words: line.words.clone() }).collect();
    let mut taken = vec![false; fine_words.len()];
    let rough_cores: Vec<Vec<char>> = rough_words.iter().map(|&(l, w)| core(&rough[l].words[w].text)).collect();
    let mut heard = vec![false; rough_words.len()];
    for &(r, _) in &pairs {
        heard[r] = true;
    }
    // A rough word only the rough engine heard, said right beside rough word `r` (within half a second).
    let beside = |r: usize, other: Option<usize>| {
        other.filter(|&other| other < rough_words.len() && !heard[other]).is_some_and(|other| {
            let (a, b) = (&rough[rough_words[r.min(other)].0].words[rough_words[r.min(other)].1], &rough[rough_words[r.max(other)].0].words[rough_words[r.max(other)].1]);
            b.from.saturating_sub(a.to) <= second.max(1) / 2
        })
    };
    // The rough word each fine word is, and each word of the lines as a rough word (`None`: added).
    let mut is_rough: Vec<Option<usize>> = vec![None; fine_words.len()];
    let mut made_of: Vec<Vec<Option<usize>>> = Vec::new();
    for (r, &(l, _)) in rough_words.iter().enumerate() {
        made_of.resize(made_of.len().max(l + 1), Vec::new());
        made_of[l].push(Some(r));
    }
    made_of.resize(lines.len(), Vec::new());
    for (r, f) in pairs {
        let (l, w) = rough_words[r];
        taken[f] = true;
        is_rough[f] = Some(r);
        let said = core(&fine_words[f].text);
        // Digits over one word of a number spelled in several, or two words run together over
        // one of them: no correction.
        let digits = said.iter().any(char::is_ascii_digit) && !rough_cores[r].iter().any(char::is_ascii_digit);
        if (digits && (beside(r, r.checked_sub(1)) || beside(r, Some(r + 1)))) || runs_together(&said, r, &rough_cores) {
            continue;
        }
        let word = &mut lines[l].words[w];
        word.text = styled(&fine_words[f].text, &word.text);
    }
    for (f, word) in fine_words.iter().enumerate().filter(|(f, _)| !taken[*f]) {
        // The rough words the fine engine said it between: its order of words is surer than its
        // times ("za" of "za sada" timed after "sada").
        let said_after = is_rough[..f].iter().rev().find_map(|r| *r);
        let said_before = is_rough[f + 1..].iter().find_map(|r| *r);
        let at = middle(word);
        let place = lines.iter().position(|line| line.from <= at && at < line.to.max(line.from + 1)).or_else(|| (0..lines.len()).min_by_key(|&l| lines[l].from.abs_diff(at)));
        match place {
            Some(l) => {
                let line = &mut lines[l];
                // In the order said: of two that begin together the shorter is the first.
                let index = line.words.iter().position(|kept| (kept.from, kept.to) > (word.from, word.to)).unwrap_or(line.words.len());
                let least = said_after.and_then(|r| made_of[l].iter().position(|made| *made == Some(r))).map_or(0, |i| i + 1);
                let most = said_before.and_then(|r| made_of[l].iter().position(|made| *made == Some(r))).unwrap_or(line.words.len());
                let index = if least <= most { index.clamp(least, most) } else { index };
                made_of[l].insert(index, None);
                let mut word = word.clone();
                // Within a sentence the fine engine's capital (it begins each of its lines
                // with one) is not a capital.
                if index > 0 {
                    word.text = lowered_first(&word.text);
                }
                // No word lies inside another: one added inside the word before it shares its
                // time, and ends where the word after it begins.
                if let Some(before) = index.checked_sub(1).map(|i| &mut line.words[i]).filter(|before| before.from < word.from && word.from < before.to) {
                    word.to = word.to.max(before.to);
                    before.to = word.from;
                }
                if let Some(after) = line.words.get_mut(index).filter(|after| after.from < word.to) {
                    if after.from <= word.from && word.from < after.to {
                        // Said before the word it is timed inside: the two share that time by
                        // their letters.
                        let (own, other) = (core(&word.text).len().max(1) as u64, core(&after.text).len().max(1) as u64);
                        let cut = after.from + (after.to - after.from) * own / (own + other);
                        (word.from, word.to, after.from) = (after.from, cut, cut);
                    } else if word.to < after.to {
                        after.from = word.to;
                    } else {
                        word.to = after.from.max(word.from);
                    }
                }
                line.words.insert(index, word);
            }
            None => {
                lines.push(Line { from: word.from, to: word.to, text: String::new(), words: vec![word.clone()] });
                made_of.push(vec![None]);
            }
        }
    }
    for line in &mut lines {
        line.text = line.words.iter().map(|word| word.text.as_str()).collect::<Vec<_>>().join(" ");
    }
    lines
}

fn middle(word: &Word) -> u64 {
    (word.from + word.to.max(word.from)) / 2
}

/// The pairs (rough index, fine index) of the cheapest alignment of the two lists, in order.
fn align(rough: &[&Word], fine: &[Word], second: u64) -> Vec<(usize, usize)> {
    let (n, m) = (rough.len(), fine.len());
    if n == 0 || m == 0 {
        return Vec::new();
    }
    let cores_r: Vec<Vec<char>> = rough.iter().map(|word| core(&word.text)).collect();
    let cores_f: Vec<Vec<char>> = fine.iter().map(|word| core(&word.text)).collect();
    let pair = |i: usize, j: usize| -> Option<f64> {
        let apart = middle(rough[i]).abs_diff(middle(&fine[j])) as f64 / second as f64;
        (apart <= FARTHEST_SECONDS).then(|| (1.0 - similarity(&cores_r[i], &cores_f[j])) + apart * 0.5)
    };
    // 0 match, 1 rough alone, 2 fine alone.
    let mut came = vec![0u8; (n + 1) * (m + 1)];
    let mut before: Vec<f64> = (0..=m).map(|j| j as f64 * ALONE).collect();
    for j in 1..=m {
        came[j] = 2;
    }
    for i in 1..=n {
        let mut row = vec![0.0; m + 1];
        row[0] = i as f64 * ALONE;
        came[i * (m + 1)] = 1;
        for j in 1..=m {
            let mut best = (before[j] + ALONE, 1u8);
            if row[j - 1] + ALONE < best.0 {
                best = (row[j - 1] + ALONE, 2);
            }
            if let Some(cost) = pair(i - 1, j - 1) {
                if before[j - 1] + cost < best.0 {
                    best = (before[j - 1] + cost, 0);
                }
            }
            row[j] = best.0;
            came[i * (m + 1) + j] = best.1;
        }
        before = row;
    }
    let (mut i, mut j, mut pairs) = (n, m, Vec::new());
    while i > 0 || j > 0 {
        match came[i * (m + 1) + j] {
            0 => {
                pairs.push((i - 1, j - 1));
                i -= 1;
                j -= 1;
            }
            1 => i -= 1,
            _ => j -= 1,
        }
    }
    pairs.reverse();
    pairs
}

/// Whether `said` (a fine word's core) is the rough word `r` run together with a rough word near
/// it (within three words): it begins or ends with that word and the rest is the other one.
fn runs_together(said: &[char], r: usize, rough: &[Vec<char>]) -> bool {
    let own = &rough[r];
    if own.is_empty() || said.len() <= own.len() {
        return false;
    }
    let rest = if said.ends_with(own) {
        &said[..said.len() - own.len()]
    } else if said.starts_with(own) {
        &said[own.len()..]
    } else {
        return false;
    };
    let near = r.saturating_sub(3)..(r + 4).min(rough.len());
    rest.len() >= 2 && near.filter(|&other| other != r).any(|other| rough[other] == rest)
}

/// A word's letters and digits, lower case.
fn core(text: &str) -> Vec<char> {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// How alike two words are, 0 to 1 (edit distance over the longer).
fn similarity(a: &[char], b: &[char]) -> f64 {
    let longest = a.len().max(b.len());
    if longest == 0 {
        return 1.0;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (up + 1).min(row[j] + 1).min(diagonal + usize::from(ca != cb));
            diagonal = up;
        }
    }
    1.0 - row[b.len()] as f64 / longest as f64
}

/// A fine word whose letters run into digits with no space ("tih120", the model writes numbers
/// so) as two words over its frames, by their letters.
fn split_glued(word: &Word) -> Vec<Word> {
    let chars: Vec<char> = word.text.chars().collect();
    let Some(at) = (1..chars.len()).find(|&i| chars[i - 1].is_alphabetic() && chars[i].is_ascii_digit()) else { return vec![word.clone()] };
    let (left, right): (String, String) = (chars[..at].iter().collect(), chars[at..].iter().collect());
    let span = word.to.saturating_sub(word.from);
    let cut = word.from + span * at as u64 / chars.len() as u64;
    let mut out = vec![Word { from: word.from, to: cut, text: left }];
    out.extend(split_glued(&Word { from: cut, to: word.to, text: right }));
    out
}

fn lowered_first(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_lowercase().chain(letters).collect()).unwrap_or_default()
}

/// `said` (the fine word) written as `rough` is written: its leading and trailing punctuation and
/// its capital; the same word in another case keeps the rough one as it is (a name, an acronym).
fn styled(said: &str, rough: &str) -> String {
    let core_start = rough.find(char::is_alphanumeric).unwrap_or(rough.len());
    let core_end = rough.rfind(char::is_alphanumeric).map_or(core_start, |at| at + rough[at..].chars().next().map_or(1, char::len_utf8));
    let (before, core, after) = (&rough[..core_start], &rough[core_start..core_end], &rough[core_end..]);
    if core.to_lowercase() == said.to_lowercase() {
        return rough.to_string();
    }
    let mut said = said.trim_end_matches(|c: char| after.contains(c) && !c.is_alphanumeric()).to_string();
    // The capital is the rough one's: the fine engine begins each of its lines with one.
    let mut letters = said.chars();
    let first = letters.next();
    said = match first {
        Some(first) if core.chars().next().is_some_and(char::is_uppercase) => first.to_uppercase().chain(letters).collect(),
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => String::new(),
    };
    format!("{before}{said}{after}")
}

/// `lines` without echoes (user 2026-11-24: every word of a statement twice, "ne ne možemo
/// možemo"): a word whose time overlaps a word kept just before it in the same line, with the
/// same core, is the same word heard by a second engine, not said again (a word said again
/// starts after the one before ends). Of the two, the one that carries the rough engine's writing
/// (its punctuation, its capital) stays, wherever it stands (audit R-11: a fine word could come
/// first and the rough one went); the last word of the line before counts too. A line's text is
/// written again when one of its words goes or changes.
pub fn without_echoes(lines: &[Line]) -> Vec<Line> {
    let same = |kept: &Word, word: &Word| kept.from < word.to.max(word.from + 1) && word.from < kept.to.max(kept.from + 1) && core(&kept.text) == core(&word.text);
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    for line in lines {
        let mut words: Vec<Word> = Vec::with_capacity(line.words.len());
        let mut changed = false;
        for word in &line.words {
            if let Some(kept) = words.iter_mut().rev().take(2).find(|kept| same(kept, word)) {
                if writing(&word.text) > writing(&kept.text) {
                    *kept = word.clone();
                }
                changed = true;
                continue;
            }
            // The first word of a line against the last one of the line before.
            if words.is_empty() {
                if let Some(before) = out.last_mut().filter(|before| before.words.last().is_some_and(|last| same(last, word))) {
                    let last = before.words.last_mut().expect("a last word");
                    if writing(&word.text) > writing(&last.text) {
                        *last = word.clone();
                        before.text = text_of(&before.words);
                    }
                    changed = true;
                    continue;
                }
            }
            words.push(word.clone());
        }
        if !changed {
            out.push(line.clone());
            continue;
        }
        // A line that was only echoes goes.
        if words.is_empty() {
            continue;
        }
        out.push(Line { from: line.from, to: line.to, text: text_of(&words), words });
    }
    out
}

fn text_of(words: &[Word]) -> String {
    words.iter().map(|word| word.text.as_str()).collect::<Vec<_>>().join(" ")
}

/// How much of the rough engine's writing a word carries: its marks (punctuation) and a capital.
fn writing(text: &str) -> usize {
    let marks = text.chars().filter(|c| !c.is_alphanumeric()).count();
    marks + usize::from(text.chars().find(|c| c.is_alphanumeric()).is_some_and(char::is_uppercase))
}
