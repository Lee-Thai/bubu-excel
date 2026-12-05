//! Vietnamese collation: a key per string, compared letter by letter, then by tones.

use std::cmp::Ordering;

/// Alphabet order; f, j, w, z (not Vietnamese letters) sit where Latin puts them.
const ALPHABET: &str = "aăâbcdđeêfghijklmnoôơpqrstuưvwxyz";

/// Each vowel with its tones in dictionary order: none, huyền, hỏi, ngã, sắc, nặng.
pub(crate) const TONED: [&str; 12] = [
    "aàảãáạ",
    "ăằẳẵắặ",
    "âầẩẫấậ",
    "eèẻẽéẹ",
    "êềểễếệ",
    "iìỉĩíị",
    "oòỏõóọ",
    "ôồổỗốộ",
    "ơờởỡớợ",
    "uùủũúụ",
    "ưừửữứự",
    "yỳỷỹýỵ",
];

/// Primary weights: other characters (spaces, punctuation…) < digits < letters.
const DIGIT_BASE: u32 = 0x11_0000;
const LETTER_BASE: u32 = DIGIT_BASE + 10;

/// Comparison key of a string: compare keys with `Ord` to sort.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SortKey {
    letters: Vec<u32>,
    tones: Vec<u8>,
}

/// Base letter and tone (0 = none) of a lowercase precomposed character.
pub(crate) fn split(c: char) -> (char, u8) {
    for row in TONED {
        if let Some(tone) = row.chars().position(|t| t == c) {
            return (row.chars().next().unwrap_or(c), tone as u8);
        }
    }
    (c, 0)
}

fn weight(c: char) -> u32 {
    if let Some(i) = ALPHABET.chars().position(|a| a == c) {
        return LETTER_BASE + i as u32;
    }
    if let Some(d) = c.to_digit(10) {
        return DIGIT_BASE + d;
    }
    if c.is_alphabetic() {
        // Letters of other scripts: after the Vietnamese alphabet, by code point.
        return LETTER_BASE + ALPHABET.chars().count() as u32 + c as u32;
    }
    c as u32
}

/// Applies a combining mark (text typed in decomposed form) to the previous letter.
pub(crate) fn combine(base: char, tone: u8, mark: char) -> Option<(char, u8)> {
    let tone_of = |t: u8| Some((base, t));
    match mark {
        '\u{0300}' => tone_of(1),
        '\u{0309}' => tone_of(2),
        '\u{0303}' => tone_of(3),
        '\u{0301}' => tone_of(4),
        '\u{0323}' => tone_of(5),
        '\u{0306}' if base == 'a' => Some(('ă', tone)),
        '\u{0302}' => match base {
            'a' => Some(('â', tone)),
            'e' => Some(('ê', tone)),
            'o' => Some(('ô', tone)),
            _ => None,
        },
        '\u{031B}' => match base {
            'o' => Some(('ơ', tone)),
            'u' => Some(('ư', tone)),
            _ => None,
        },
        _ => None,
    }
}

/// Sort key of `s`, ignoring case and surrounding spaces.
pub fn sort_key(s: &str) -> SortKey {
    let mut parts: Vec<(char, u8)> = Vec::new();
    for c in s.trim().chars().flat_map(char::to_lowercase) {
        if let Some(last) = parts.last_mut() {
            if let Some(next) = combine(last.0, last.1, c) {
                *last = next;
                continue;
            }
        }
        parts.push(split(c));
    }
    SortKey {
        letters: parts.iter().map(|&(c, _)| weight(c)).collect(),
        tones: parts.iter().map(|&(_, t)| t).collect(),
    }
}

/// Compares two strings in Vietnamese order (letters first, tones only to break ties).
pub fn compare(a: &str, b: &str) -> Ordering {
    sort_key(a).cmp(&sort_key(b))
}
