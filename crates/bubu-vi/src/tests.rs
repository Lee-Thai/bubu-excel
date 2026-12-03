use super::*;
use std::cmp::Ordering;

fn sorted(words: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = words.iter().map(|s| s.to_string()).collect();
    v.sort_by(|a, b| compare(a, b));
    v
}

#[test]
fn letters_follow_the_vietnamese_alphabet() {
    assert_eq!(
        sorted(&["đen", "dê", "ăn", "an", "ân", "bò", "ơn", "ôm", "om", "ưu", "uy"]),
        ["an", "ăn", "ân", "bò", "dê", "đen", "om", "ôm", "ơn", "uy", "ưu"]
    );
}

#[test]
fn tones_only_break_ties_in_dictionary_order() {
    assert_eq!(
        sorted(&["má", "mạ", "mà", "ma", "mã", "mả"]),
        ["ma", "mà", "mả", "mã", "má", "mạ"]
    );
    // The letters decide before tones: "mà" < "mac".
    assert_eq!(compare("mà", "mac"), Ordering::Less);
}

#[test]
fn case_and_spaces_are_ignored() {
    assert_eq!(compare("Đào", "đào"), Ordering::Equal);
    assert_eq!(compare(" an", "an"), Ordering::Equal);
    assert_eq!(compare("Bình", "an"), Ordering::Greater);
}

#[test]
fn decomposed_text_sorts_like_precomposed() {
    // "Việt" typed with combining marks: e + circumflex + dot below.
    assert_eq!(compare("Vie\u{0302}\u{0323}t", "Việt"), Ordering::Equal);
    assert_eq!(compare("o\u{031B}n", "ơn"), Ordering::Equal);
}

#[test]
fn punctuation_before_digits_before_letters() {
    assert_eq!(sorted(&["b", "2", "-", "a", "10"]), ["-", "10", "2", "a", "b"]);
}
