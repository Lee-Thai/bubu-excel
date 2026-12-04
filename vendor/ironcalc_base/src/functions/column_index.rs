//! Bubu patch 0006: indexes of single columns, built once per evaluation pass.
//!
//! A ledger has thousands of `VLOOKUP(code, List!$A:$C, 2, 0)` and
//! `COUNTIF($B:$B, B2)`: each formula used to walk the whole column, so the
//! work grew with rows x formulas. The first formula that needs a column now
//! evaluates it once and files every value by what an equality test can match;
//! the others read the candidates from the index and check only those with the
//! usual predicate, so results are the same as walking the column.
//!
//! The index is only used during a pass (the values of a column cannot change
//! within one) and only when the workbook has no dynamic arrays: a formula that
//! reads a column through the index does not put the cells on record, and the
//! records are what spills are checked against.

use std::collections::HashMap;
use std::sync::Arc;

use crate::{
    calc_result::{CalcResult, Range},
    expressions::{token::is_english_error_string, types::CellReferenceIndex},
    locale::Locale,
    model::Model,
    number_format::{parse_finite_number, to_excel_precision},
};

use super::util::parse_date_criterion;

/// Columns shorter than this are walked: building an index would cost more.
const MIN_ROWS: i32 = 64;

/// `(sheet, column, first row, last row)`.
pub(crate) type ColumnKey = (u32, i32, i32, i32);

/// The values of a column, by row offset from its first row (ascending).
#[derive(Default)]
pub(crate) struct ColumnIndex {
    /// Text cells by their lowercase text.
    text: HashMap<String, Vec<u32>>,
    /// Number cells by the bits of their value.
    numbers: HashMap<u64, Vec<u32>>,
    /// Number cells by the bits of their value at Excel's 15 digits: first offset.
    rounded: HashMap<u64, u32>,
    /// Text cells that read as a number ("12"): a number criterion matches them.
    numeric_text: Vec<u32>,
}

/// What an exact lookup or an equality criterion looks for, when the index can answer it.
#[derive(Debug, PartialEq)]
pub(crate) enum Probe {
    /// Lowercase text without wildcards.
    Text(String),
    /// A number of magnitude at least 1: within `f64::EPSILON` of it there is
    /// at most the number itself and its two neighbours.
    Number(f64),
}

fn bits(f: f64) -> u64 {
    // -0 and 0 are the same value.
    if f == 0.0 {
        0
    } else {
        f.to_bits()
    }
}

impl ColumnIndex {
    fn add(&mut self, offset: u32, value: &CalcResult) {
        match value {
            CalcResult::String(s) => {
                self.text.entry(s.to_lowercase()).or_default().push(offset);
                if parse_finite_number(s).is_some() {
                    self.numeric_text.push(offset);
                }
            }
            CalcResult::Number(f) => {
                self.numbers.entry(bits(*f)).or_default().push(offset);
                self.rounded
                    .entry(bits(to_excel_precision(*f, 15)))
                    .or_insert(offset);
            }
            _ => {}
        }
    }

    /// First offset an exact lookup (VLOOKUP, MATCH 0) matches: text equal
    /// ignoring case, or a number equal at 15 digits (`compare_values`).
    pub(crate) fn first(&self, probe: &Probe) -> Option<u32> {
        match probe {
            Probe::Text(t) => self.text.get(t).map(|v| v[0]),
            Probe::Number(f) => self.rounded.get(&bits(to_excel_precision(*f, 15))).copied(),
        }
    }

    /// Offsets an equality criterion (COUNTIF, SUMIF...) can match, ascending.
    /// A superset: the caller still applies the criterion to each.
    pub(crate) fn candidates(&self, probe: &Probe) -> Vec<u32> {
        match probe {
            Probe::Text(t) => self.text.get(t).cloned().unwrap_or_default(),
            Probe::Number(f) => {
                let mut found = self.numeric_text.clone();
                for n in [f.next_down(), *f, f.next_up()] {
                    if let Some(v) = self.numbers.get(&bits(n)) {
                        found.extend_from_slice(v);
                    }
                }
                found.sort_unstable();
                found.dedup();
                found
            }
        }
    }
}

/// The probe for an exact lookup of `value` (VLOOKUP/MATCH with exact match).
pub(crate) fn lookup_probe(value: &CalcResult) -> Option<Probe> {
    match value {
        CalcResult::String(s) if !s.contains(['*', '?', '~']) => {
            Some(Probe::Text(s.to_lowercase()))
        }
        CalcResult::Number(f) if to_excel_precision(*f, 15).abs() >= 1.0 => Some(Probe::Number(*f)),
        _ => None,
    }
}

/// The probe for a criterion, if it is a plain equality the index can answer
/// (see `build_criteria`): text that is not a number, boolean, error, date or
/// pattern, or a number. Never one that matches empty cells.
pub(crate) fn criterion_probe(criterion: &CalcResult, locale: &Locale) -> Option<Probe> {
    let number = |f: f64| (f.abs() >= 1.0).then_some(Probe::Number(f));
    match criterion {
        CalcResult::Number(f) => number(*f),
        CalcResult::String(s) => {
            if s.starts_with(['<', '>']) {
                return None;
            }
            let v = s.strip_prefix('=').unwrap_or(s);
            if let Some(f) = parse_finite_number(v) {
                return number(f);
            }
            if v.is_empty()
                || v.to_lowercase().parse::<bool>().is_ok()
                || is_english_error_string(v)
                || v.contains(['*', '?'])
                || parse_date_criterion(v, locale).is_some()
            {
                return None;
            }
            Some(Probe::Text(v.to_lowercase()))
        }
        _ => None,
    }
}

impl Model<'_> {
    /// The last used row and column of a sheet. Measuring walks every cell of
    /// the sheet, and every whole-column read needs it, so within a pass
    /// without dynamic arrays (where nothing can add a cell) it is measured
    /// once per sheet.
    pub(crate) fn used_area(&mut self, sheet: u32) -> Result<(i32, i32), String> {
        if let Some(area) = self.evaluation.used_areas.get(&sheet) {
            return Ok(*area);
        }
        let dimension = self
            .workbook
            .worksheet(sheet)
            .map_err(|_| format!("Invalid worksheet index: '{sheet}'"))?
            .dimension();
        let area = (dimension.max_row, dimension.max_column);
        if self.evaluation.in_pass && !self.evaluation.track_seen {
            self.evaluation.used_areas.insert(sheet, area);
        }
        Ok(area)
    }

    /// Turns patch 0006 on or off (on by default): column indexes, and exact
    /// VLOOKUP/MATCH reading only the used area of a column. Off, lookups and
    /// criteria walk their ranges as IronCalc does. For tests that compare
    /// both ways, and as a way back should an index ever be suspected.
    pub fn set_column_index_enabled(&mut self, enabled: bool) {
        self.evaluation.column_index_enabled = enabled;
    }

    /// The index of rows `row1..=row2` of `column`, built on first use in this
    /// pass. None when the index cannot be used: outside a pass, with dynamic
    /// arrays, for a short column, or when a cell of the column is being
    /// evaluated (reading it would close a loop that walking might not reach).
    pub(crate) fn column_index(
        &mut self,
        sheet: u32,
        column: i32,
        row1: i32,
        row2: i32,
    ) -> Option<Arc<ColumnIndex>> {
        let state = &self.evaluation;
        if !state.column_index_enabled
            || !state.in_pass
            || state.track_seen
            || row2 - row1 + 1 < MIN_ROWS
        {
            return None;
        }
        let key: ColumnKey = (sheet, column, row1, row2);
        if let Some(index) = state.column_indexes.get(&key) {
            return Some(Arc::clone(index));
        }
        if state
            .stack
            .iter()
            .any(|c| c.sheet == sheet && c.column == column && (row1..=row2).contains(&c.row))
        {
            return None;
        }
        let mut index = ColumnIndex::default();
        for row in row1..=row2 {
            let value = self.evaluate_cell(CellReferenceIndex { sheet, row, column });
            if self.evaluation.restart.is_some() || self.evaluation.unwinding {
                // What was read is not final: nothing is kept.
                return None;
            }
            index.add((row - row1) as u32, &value);
        }
        let index = Arc::new(index);
        self.evaluation
            .column_indexes
            .insert(key, Arc::clone(&index));
        Some(index)
    }
}

impl Model<'_> {
    /// Offsets, from the first row of the ranges, of the rows that can meet
    /// every criterion, read from the index of the criterion with the fewest
    /// candidates. `ranges` and `criteria` are parallel; every range is one
    /// column, `height` rows from its first row. None when no criterion can
    /// use an index: the caller walks the rows. The caller still checks every
    /// criterion on every candidate.
    pub(crate) fn criteria_candidates(
        &mut self,
        ranges: &[Range],
        criteria: &[CalcResult],
        height: i32,
    ) -> Option<Vec<u32>> {
        if ranges.iter().any(|r| r.left.column != r.right.column) {
            return None;
        }
        let mut best: Option<Vec<u32>> = None;
        for (range, criterion) in ranges.iter().zip(criteria) {
            let Some(probe) = criterion_probe(criterion, self.locale) else {
                continue;
            };
            let (sheet, column, top) = (range.left.sheet, range.left.column, range.left.row);
            let bottom = top + height - 1;
            let last = match self.clip_to_used_area(sheet, top, column, bottom, column) {
                Ok((last, _)) => last.min(bottom),
                Err(_) => continue,
            };
            if last < top {
                // Nothing in the used area: the criterion, which never matches
                // an empty cell, matches nothing.
                return Some(Vec::new());
            }
            let Some(index) = self.column_index(sheet, column, top, last) else {
                continue;
            };
            let found = index.candidates(&probe);
            if best.as_ref().is_none_or(|b| found.len() < b.len()) {
                best = Some(found);
            }
        }
        best
    }
}
