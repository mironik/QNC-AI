//! A word heard twice at the same time is read once (transcripts made before 2026-12-27 by two
//! engines, the second correcting the first, may hold such words).

use crate::{Line, Word};

/// A word's letters and digits, lower case.
fn core(text: &str) -> Vec<char> {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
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
