//! bubu-vi: Vietnamese text handling. For now, sorting in Vietnamese alphabetical order
//! (a ă â b c d đ e ê … ư v x y), with tones ordered as in dictionaries:
//! none, huyền, hỏi, ngã, sắc, nặng. Case is ignored, like Excel.

mod collate;

pub use collate::{compare, sort_key, SortKey};

#[cfg(test)]
mod tests;
