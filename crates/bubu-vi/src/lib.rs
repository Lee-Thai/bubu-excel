//! bubu-vi: Vietnamese text handling. Sorting in Vietnamese alphabetical order
//! (a ă â b c d đ e ê … ư v x y), with tones ordered as in dictionaries:
//! none, huyền, hỏi, ngã, sắc, nặng; case is ignored, like Excel. Finding
//! text with or without case and diacritics (Find and Replace).

mod collate;
mod search;

pub use collate::{compare, sort_key, SortKey};
pub use search::{find_all, replace_all, same_text, MatchOptions};

#[cfg(test)]
mod tests;
