//! Finding text the way a Vietnamese user means it: optionally ignoring case,
//! optionally ignoring diacritics ("duc" finds "Đức"), and whatever way the
//! diacritics were typed (precomposed "ệ" or "e" followed by combining marks).

use crate::collate::{combine, split, TONED};

/// How to compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MatchOptions {
    /// "A" and "a" differ.
    pub case: bool,
    /// "đức" and "duc" differ.
    pub marks: bool,
}

/// One character of the compared form, and the bytes of the original it comes from.
struct Part {
    base: char,
    tone: u8,
    upper: bool,
    start: usize,
    end: usize,
}

fn is_combining(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

/// The letter without its marks: ă â → a, đ → d, ê → e, ô ơ → o, ư → u.
fn bare(c: char) -> char {
    match c {
        'ă' | 'â' => 'a',
        'đ' => 'd',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        _ => c,
    }
}

/// The precomposed letter for a base and a tone.
fn compose(base: char, tone: u8) -> char {
    TONED
        .iter()
        .find(|row| row.starts_with(base))
        .and_then(|row| row.chars().nth(tone as usize))
        .unwrap_or(base)
}

fn parts(s: &str) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for (i, c) in s.char_indices() {
        let end = i + c.len_utf8();
        if is_combining(c) {
            if let Some(last) = out.last_mut() {
                if let Some((base, tone)) = combine(last.base, last.tone, c) {
                    last.base = base;
                    last.tone = tone;
                }
                // A mark that does not combine is dropped with its letter's span.
                last.end = end;
                continue;
            }
        }
        let lower = c.to_lowercase().next().unwrap_or(c);
        let (base, tone) = split(lower);
        out.push(Part {
            base,
            tone,
            upper: c != lower,
            start: i,
            end,
        });
    }
    out
}

fn shown(p: &Part, opts: MatchOptions) -> char {
    let c = if opts.marks {
        compose(p.base, p.tone)
    } else {
        bare(p.base)
    };
    if opts.case && p.upper {
        c.to_uppercase().next().unwrap_or(c)
    } else {
        c
    }
}

/// The byte ranges of `haystack` where `needle` is found, left to right, not
/// overlapping. An empty needle is found nowhere.
pub fn find_all(haystack: &str, needle: &str, opts: MatchOptions) -> Vec<(usize, usize)> {
    let hay = parts(haystack);
    let hay_chars: Vec<char> = hay.iter().map(|p| shown(p, opts)).collect();
    let pat: Vec<char> = parts(needle).iter().map(|p| shown(p, opts)).collect();
    let mut out = Vec::new();
    if pat.is_empty() || pat.len() > hay_chars.len() {
        return out;
    }
    let mut i = 0;
    while i + pat.len() <= hay_chars.len() {
        if hay_chars[i..i + pat.len()] == pat[..] {
            out.push((hay[i].start, hay[i + pat.len() - 1].end));
            i += pat.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Whether `a` and `b` are the same text under `opts` (ignoring surrounding spaces).
pub fn same_text(a: &str, b: &str, opts: MatchOptions) -> bool {
    let a: Vec<char> = parts(a.trim()).iter().map(|p| shown(p, opts)).collect();
    let b: Vec<char> = parts(b.trim()).iter().map(|p| shown(p, opts)).collect();
    a == b
}

/// `haystack` with every match of `needle` replaced by `with`.
pub fn replace_all(haystack: &str, needle: &str, with: &str, opts: MatchOptions) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (start, end) in find_all(haystack, needle, opts) {
        out.push_str(&haystack[at..start]);
        out.push_str(with);
        at = end;
    }
    out.push_str(&haystack[at..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOSE: MatchOptions = MatchOptions {
        case: false,
        marks: false,
    };
    const MARKS: MatchOptions = MatchOptions {
        case: false,
        marks: true,
    };
    const EXACT: MatchOptions = MatchOptions {
        case: true,
        marks: true,
    };

    #[test]
    fn ignores_marks_and_case_when_asked() {
        assert_eq!(find_all("Công ty Đức Thành", "duc", LOOSE), vec![(9, 15)]);
        assert!(find_all("Công ty Đức Thành", "duc", MARKS).is_empty());
        assert_eq!(find_all("Công ty Đức Thành", "đức", MARKS).len(), 1);
        assert!(find_all("Công ty Đức Thành", "đức", EXACT).is_empty());
        assert_eq!(find_all("Công ty Đức Thành", "Đức", EXACT).len(), 1);
        let upper = MatchOptions {
            case: true,
            marks: false,
        };
        assert_eq!(find_all("ĐỨC đức", "DUC", upper).len(), 1);
    }

    #[test]
    fn decomposed_text_matches_precomposed() {
        // "Nguyễn" typed as e + circumflex + tilde.
        let decomposed = "Nguye\u{0302}\u{0303}n";
        assert_eq!(find_all(decomposed, "nguyễn", MARKS), vec![(0, decomposed.len())]);
        assert_eq!(find_all("Nguyễn", "nguye\u{0302}\u{0303}n", MARKS).len(), 1);
        assert!(find_all(decomposed, "nguyen", MARKS).is_empty());
        assert_eq!(find_all(decomposed, "nguyen", LOOSE).len(), 1);
    }

    #[test]
    fn replaces_in_the_original_text() {
        assert_eq!(
            replace_all("Hà Nội, HA NOI, ha noi", "ha noi", "HN", LOOSE),
            "HN, HN, HN"
        );
        assert_eq!(replace_all("aaa", "aa", "b", LOOSE), "ba");
        assert_eq!(replace_all("Đức", "", "x", LOOSE), "Đức");
        assert!(same_text(" Đức ", "duc", LOOSE));
        assert!(!same_text("Đức Anh", "duc", LOOSE));
    }
}
