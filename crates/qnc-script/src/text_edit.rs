//! A statement edited as text (user 2026-11-06: "maybe the best option is a plain classic text
//! edit: what is deleted in the text is deleted in the sound"). The words of a part are its text;
//! the user deletes words (or, where the letters are laid, letters) in it as in any editor, and
//! what the edited text no longer says is cut out of the part's picture and sound together. Text
//! typed in is not said anywhere and is not kept: only what was said can stay.

use crate::TimedWord;

/// The text of a part's words, as the editor shows it: one space between words.
pub fn text_of(words: &[TimedWord]) -> String {
    words.iter().map(|word| word.text.as_str()).collect::<Vec<_>>().join(" ")
}

/// One thing said, kept or not: a word, or a letter of a word whose letters are laid.
struct Unit {
    from: u64,
    to: u64,
    kept: bool,
}

/// What of the part `[from, to)` the edited text still says: the clip ranges kept, in order.
/// A word the text no longer has is cut from its start to its end; a word only shortened keeps
/// its remaining letters when they are laid, else stays whole. Cut at the part's start or end,
/// the part is only shorter; a pause between two kept words stays.
pub fn kept_ranges(words: &[TimedWord], edited: &str, (from, to): (u64, u64)) -> Vec<(u64, u64)> {
    let edited: Vec<&str> = edited.split_whitespace().collect();
    let said: Vec<&str> = words.iter().map(|word| word.text.as_str()).collect();
    let pairs = align(&said, &edited, |a, b| a == b);
    let mut units = Vec::new();
    let mut at = (0usize, 0usize);
    let step = |units: &mut Vec<Unit>, at: (usize, usize), word_end: usize, edit_end: usize| {
        // The words between two matched ones: each keeps what an edited token in its place still
        // has of it (in order), the rest is gone.
        let gap_words = at.0..word_end;
        let gap_edits: Vec<&str> = edited[at.1..edit_end].to_vec();
        let mut edits = gap_edits.iter().peekable();
        for word in &words[gap_words] {
            let shortened = edits.peek().filter(|edit| is_within(edit, &word.text)).copied();
            if let Some(edit) = shortened {
                edits.next();
                units.extend(letters_kept(word, edit));
            } else {
                units.push(Unit { from: word.from, to: word.to.max(word.from + 1), kept: false });
            }
        }
    };
    for (word, edit) in pairs {
        step(&mut units, at, word, edit);
        units.push(Unit { from: words[word].from, to: words[word].to.max(words[word].from + 1), kept: true });
        at = (word + 1, edit + 1);
    }
    step(&mut units, at, words.len(), edited.len());
    cut(&units, (from, to))
}

/// The part's range less every run of units not kept.
fn cut(units: &[Unit], (from, to): (u64, u64)) -> Vec<(u64, u64)> {
    let mut kept: Vec<(u64, u64)> = Vec::new();
    let mut start = from;
    let mut index = 0;
    while index < units.len() {
        if units[index].kept {
            index += 1;
            continue;
        }
        let first = index;
        while index < units.len() && !units[index].kept {
            index += 1;
        }
        let cut_from = if first == 0 { from } else { units[first].from.max(start) };
        let cut_to = if index == units.len() { to } else { units[index - 1].to.min(units[index].from) };
        if cut_from > start {
            kept.push((start, cut_from.min(to)));
        }
        start = cut_to.max(start);
    }
    if start < to {
        kept.push((start, to));
    }
    kept.retain(|(from, to)| to > from);
    kept
}

/// The cuts of `kept` settled on the quiet of the sound (user 2026-11-30: "krivo izrezuje
/// rijeci, ne dodaje razmak za ritam govora"): the time a transcript gives a word is a few frames
/// off its voice, so a cut laid on it clips the word that stays. Every cut made inside the part
/// `[from, to)` (not the part's own start and end) that falls in voice goes to the nearest quiet
/// within `reach` frames (as far either way: away from the word that stays, so its start and its
/// tail are whole) and keeps one quiet frame as the breath between the words; a cut already in
/// the quiet stays, with the pause the speaker made. `quiet` says whether a clip frame is quiet.
/// A cut never crosses its neighbour; with no quiet in reach it stays where the words put it.
pub fn settled_on_quiet(kept: &[(u64, u64)], (from, to): (u64, u64), reach: u64, quiet: impl Fn(u64) -> bool) -> Vec<(u64, u64)> {
    // A part starts whole when the frame before it is quiet; it ends whole when the frame after
    // its last is quiet.
    let start_at = |at: u64, low: u64, high: u64| {
        let whole = |cut: u64| cut > 0 && (low..=high).contains(&cut) && quiet(cut - 1);
        if whole(at) {
            return at;
        }
        (1..=reach)
            .flat_map(|by| [at.checked_sub(by), at.checked_add(by)])
            .flatten()
            .find(|cut| whole(*cut))
            .map_or(at, |cut| if cut - 1 >= low { cut - 1 } else { cut })
    };
    let end_at = |at: u64, low: u64, high: u64| {
        let whole = |cut: u64| (low..=high).contains(&cut) && quiet(cut);
        if whole(at) {
            return at;
        }
        (1..=reach)
            .flat_map(|by| [at.checked_add(by), at.checked_sub(by)])
            .flatten()
            .find(|cut| whole(*cut))
            .map_or(at, |cut| if cut + 1 <= high { cut + 1 } else { cut })
    };
    let mut settled: Vec<(u64, u64)> = Vec::new();
    for (index, (start, end)) in kept.iter().copied().enumerate() {
        let floor = settled.last().map_or(from, |last| last.1);
        let start = if start == from { start } else { start_at(start, floor, end.saturating_sub(1)) };
        let ceiling = kept.get(index + 1).map_or(to, |next| next.0);
        let end = if end == to { end } else { end_at(end, start + 1, ceiling) };
        if end > start {
            settled.push((start, end));
        }
    }
    settled
}

/// The level under which a frame of `levels` (the sound of a part, 0..1 a frame) is quiet: twice
/// its quietest fifth, no more than half its loud and no less than an eighth of it (the rule of
/// the voice's end on the source timeline).
pub fn quiet_level(levels: &[f32]) -> f32 {
    if levels.is_empty() {
        return 0.0;
    }
    let mut sorted = levels.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let (quiet, loud) = (sorted[sorted.len() / 5], sorted[sorted.len() * 9 / 10]);
    (quiet * 2.0).min(loud * 0.5).max(loud / 8.0).max(0.008)
}

/// The letters of `word` the edited token `edit` still has, in order (a letter deleted is cut);
/// a word without laid letters stays whole.
fn letters_kept(word: &TimedWord, edit: &str) -> Vec<Unit> {
    let laid = !word.letters.is_empty() && word.letters.len() == word.text.chars().count() && word.letters.iter().all(|(_, span)| span.is_some());
    if !laid || edit == word.text {
        return vec![Unit { from: word.from, to: word.to.max(word.from + 1), kept: true }];
    }
    let letters: Vec<char> = word.text.chars().collect();
    let edit: Vec<char> = edit.chars().collect();
    let pairs = align(&letters, &edit, |a, b| a == b);
    let kept: Vec<bool> = (0..letters.len()).map(|at| pairs.iter().any(|(letter, _)| *letter == at)).collect();
    word.letters
        .iter()
        .zip(kept)
        .filter_map(|((_, span), kept)| span.map(|(from, to)| Unit { from, to: to.max(from + 1), kept }))
        .collect()
}

/// Whether `edit` is what is left of `word` with some letters deleted (its letters in order).
fn is_within(edit: &str, word: &str) -> bool {
    let mut letters = word.chars();
    !edit.is_empty() && edit.chars().all(|c| letters.any(|letter| letter == c))
}

/// The longest common subsequence of `a` and `b`: the index pairs matched, in order.
fn align<T>(a: &[T], b: &[T], same: impl Fn(&T, &T) -> bool) -> Vec<(usize, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut table = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i][j] = if same(&a[i], &b[j]) { table[i + 1][j + 1] + 1 } else { table[i + 1][j].max(table[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut pairs) = (0, 0, Vec::new());
    while i < n && j < m {
        if same(&a[i], &b[j]) {
            pairs.push((i, j));
            (i, j) = (i + 1, j + 1);
        } else if table[i + 1][j] >= table[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, from: u64, to: u64) -> TimedWord {
        TimedWord { from, to, text: text.into(), tc: String::new(), line: false, letters: Vec::new() }
    }

    fn said() -> Vec<TimedWord> {
        vec![word("ovo", 100, 110), word("je", 112, 116), word("ono", 120, 130), word("pa", 132, 136), word("dobro", 140, 160)]
    }

    #[test]
    fn what_the_edited_text_no_longer_says_is_cut_out() {
        let words = said();
        assert_eq!(text_of(&words), "ovo je ono pa dobro");
        assert_eq!(kept_ranges(&words, "ovo je ono pa dobro", (95, 170)), vec![(95, 170)], "nothing deleted");
        assert_eq!(kept_ranges(&words, "ovo je ono dobro", (95, 170)), vec![(95, 132), (136, 170)], "a filler in the middle");
        assert_eq!(kept_ranges(&words, "ovo je dobro", (95, 170)), vec![(95, 120), (136, 170)], "two words in a row: one cut");
        assert_eq!(kept_ranges(&words, "je ono pa dobro", (95, 170)), vec![(110, 170)], "at the start: only shorter");
        assert_eq!(kept_ranges(&words, "ovo je ono pa", (95, 170)), vec![(95, 140)], "at the end: only shorter");
        assert_eq!(kept_ranges(&words, "ovo   je  ono, pa dobro novo", (95, 170)), vec![(95, 120), (130, 170)], "a changed word is gone, typed text is not kept");
        assert!(kept_ranges(&words, "", (95, 170)).is_empty(), "all of it");
    }

    #[test]
    fn a_cut_in_voice_goes_to_the_quiet_beside_it_and_keeps_a_breath() {
        // "ono" is given to 130 but its voice runs on to 133; "dobro" is given from 140, its voice
        // starts at 138. Quiet only at 133..138.
        let quiet = |frame: u64| (133..138).contains(&frame);
        // The part's own start and end stay; each cut goes to the quiet and keeps one frame of it.
        assert_eq!(settled_on_quiet(&[(95, 130), (140, 170)], (95, 170), 4, quiet), vec![(95, 134), (137, 170)]);
        // A cut already in the quiet stays, with the speaker's pause.
        assert_eq!(settled_on_quiet(&[(95, 134), (137, 170)], (95, 170), 4, quiet), vec![(95, 134), (137, 170)]);
        // No quiet in reach: nothing moves.
        assert_eq!(settled_on_quiet(&[(95, 130), (140, 170)], (95, 170), 4, |_| false), vec![(95, 130), (140, 170)]);
        // Two words that touch, one cut out: the cuts never cross each other.
        assert_eq!(settled_on_quiet(&[(95, 120), (121, 170)], (95, 170), 4, |frame| frame == 123), vec![(95, 120), (123, 170)]);
        // The quiet is under the loud of the part, whatever the room.
        let level = quiet_level(&[0.15, 0.16, 0.14, 0.02, 0.015, 0.15, 0.17, 0.16, 0.01, 0.15]);
        assert!(level > 0.02 && level < 0.08, "{level}");
    }

    #[test]
    fn letters_deleted_from_a_word_are_cut_where_they_are_laid() {
        let mut words = said();
        words[4].letters = vec![('d', Some((140, 144))), ('o', Some((144, 148))), ('b', Some((148, 152))), ('r', Some((152, 156))), ('o', Some((156, 160)))];
        assert_eq!(kept_ranges(&words, "ovo je ono pa dbro", (95, 170)), vec![(95, 144), (148, 170)], "one letter");
        // Without laid letters a shortened word stays whole.
        assert_eq!(kept_ranges(&said(), "ovo je ono pa dbro", (95, 170)), vec![(95, 170)]);
    }
}
