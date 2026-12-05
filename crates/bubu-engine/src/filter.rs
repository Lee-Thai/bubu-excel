//! AutoFilter: a range whose first row holds the ▾ buttons; rows whose text in a filtered
//! column is unchecked are hidden. Settings live outside IronCalc's model, so each change
//! is tagged in the undo step and restored on undo/redo (see vendor patch 0003, `push_tag`).

use std::collections::{BTreeMap, BTreeSet};

use bubu_model::{CellAddr, CellRange};

use crate::{Engine, EngineError, Result};

/// The AutoFilter of a sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoFilter {
    /// Header row first, then the data rows. `sheet` is the sheet's position when read.
    pub range: CellRange,
    /// Column → displayed texts that are hidden ("" stands for blank cells).
    pub hidden: BTreeMap<u32, BTreeSet<String>>,
}

/// One distinct text of a filter column, for the ▾ list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterValue {
    pub text: String,
    pub shown: bool,
}

/// A filter change recorded in an undo step: (sheet id, before, after).
pub(crate) type FilterStep = (u32, Option<AutoFilter>, Option<AutoFilter>);

impl Engine {
    pub(crate) fn sheet_id(&self, sheet: u32) -> Result<u32> {
        self.model()
            .workbook
            .worksheets
            .get(sheet as usize)
            .map(|w| w.sheet_id)
            .ok_or_else(|| EngineError::Engine(format!("không có sheet {sheet}")))
    }

    /// The sheet's AutoFilter, if it has one.
    pub fn auto_filter(&self, sheet: u32) -> Option<AutoFilter> {
        let id = self.sheet_id(sheet).ok()?;
        self.filters.get(&id).map(|f| AutoFilter {
            range: CellRange { sheet, ..f.range },
            hidden: f.hidden.clone(),
        })
    }

    /// Replaces the sheet's filter settings, recorded in the current undo step.
    fn put_filter(&mut self, sheet: u32, after: Option<AutoFilter>) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        let before = self.filters.get(&id).cloned();
        if before == after {
            return Ok(());
        }
        self.next_tag += 1;
        let tag = self.next_tag;
        self.filter_steps.insert(tag, (id, before, after.clone()));
        self.user.push_tag(tag);
        self.restore_filter(id, after);
        Ok(())
    }

    pub(crate) fn restore_filter(&mut self, id: u32, state: Option<AutoFilter>) {
        match state {
            Some(f) => self.filters.insert(id, f),
            None => self.filters.remove(&id),
        };
    }

    /// Undo (`undo` true) or redo of the filter changes tagged in a step.
    pub(crate) fn replay_filter_tags(&mut self, tags: &[u64], undo: bool) {
        let apply = |e: &mut Self, tag: &u64| {
            if let Some((id, before, after)) = e.filter_steps.get(tag).cloned() {
                e.restore_filter(id, if undo { before } else { after });
            }
        };
        if undo {
            tags.iter().rev().for_each(|t| apply(self, t));
        } else {
            tags.iter().for_each(|t| apply(self, t));
        }
    }

    /// Turns the AutoFilter on over `range` (header row first), or off with None (showing
    /// the rows it hid). One undo step.
    pub fn set_auto_filter(&mut self, sheet: u32, range: Option<CellRange>) -> Result<()> {
        self.grouped(|e| {
            if let Some(old) = e.auto_filter(sheet) {
                if old.range.last_row > old.range.first_row {
                    e.set_hidden(
                        sheet,
                        crate::Axis::Rows,
                        old.range.first_row + 1,
                        old.range.last_row,
                        false,
                    )?;
                }
            }
            let new = range.map(|r| AutoFilter {
                range: CellRange { sheet, ..r },
                hidden: BTreeMap::new(),
            });
            e.put_filter(sheet, new)
        })
    }

    /// Data rows of the filter, extended down over rows filled since it was set.
    fn filter_rows(&self, f: &AutoFilter) -> Result<CellRange> {
        let mut r = f.range;
        'grow: loop {
            let next = r.last_row + 1;
            for c in r.first_col..=r.last_col {
                if !self
                    .display_text(CellAddr::new(r.sheet, next, c))?
                    .trim()
                    .is_empty()
                {
                    r.last_row = next;
                    continue 'grow;
                }
            }
            return Ok(r);
        }
    }

    /// The filter's range including rows filled under it since it was set.
    pub fn auto_filter_extent(&self, sheet: u32) -> Result<Option<CellRange>> {
        match self.auto_filter(sheet) {
            Some(f) => Ok(Some(self.filter_rows(&f)?)),
            None => Ok(None),
        }
    }

    /// Text compared by the filter: what the cell shows, trimmed.
    fn filter_text(&self, sheet: u32, row: u32, col: u32) -> Result<String> {
        Ok(self
            .display_text(CellAddr::new(sheet, row, col))?
            .trim()
            .to_string())
    }

    /// Distinct texts of column `col` in the filter's data rows, in sort order, with
    /// whether each is shown.
    pub fn filter_values(&self, sheet: u32, col: u32) -> Result<Vec<FilterValue>> {
        let Some(f) = self.auto_filter(sheet) else {
            return Ok(Vec::new());
        };
        let r = self.filter_rows(&f)?;
        let hidden = f.hidden.get(&col);
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for row in r.first_row + 1..=r.last_row {
            let text = self.filter_text(sheet, row, col)?;
            if seen.insert(text.clone()) {
                let shown = !hidden.is_some_and(|h| h.contains(&text));
                out.push((
                    self.value(CellAddr::new(sheet, row, col))?,
                    FilterValue { text, shown },
                ));
            }
        }
        // Numbers by value, then text in Vietnamese order, blanks last.
        out.sort_by(|(a, x), (b, y)| {
            use bubu_model::CellValue::Number;
            match (a, b, x.text.is_empty(), y.text.is_empty()) {
                (_, _, true, false) => std::cmp::Ordering::Greater,
                (_, _, false, true) => std::cmp::Ordering::Less,
                (Number(m), Number(n), _, _) => m.total_cmp(n),
                (Number(_), _, _, _) => std::cmp::Ordering::Less,
                (_, Number(_), _, _) => std::cmp::Ordering::Greater,
                _ => bubu_vi::compare(&x.text, &y.text),
            }
        });
        Ok(out.into_iter().map(|(_, v)| v).collect())
    }

    /// Sets the texts hidden in column `col` (empty: no criteria) and hides/shows the data
    /// rows to match every column's criteria. One undo step.
    pub fn filter_column(&mut self, sheet: u32, col: u32, hidden: BTreeSet<String>) -> Result<()> {
        let Some(mut f) = self.auto_filter(sheet) else {
            return Err(EngineError::Engine("sheet chưa bật lọc".into()));
        };
        f.range = self.filter_rows(&f)?;
        if hidden.is_empty() {
            f.hidden.remove(&col);
        } else {
            f.hidden.insert(col, hidden);
        }
        self.grouped(|e| {
            e.apply_filter(&f)?;
            e.put_filter(sheet, Some(f))
        })
    }

    /// Applies the sheet's filter again (after rows moved, e.g. a sort).
    pub(crate) fn reapply_filter(&mut self, sheet: u32) -> Result<()> {
        if let Some(mut f) = self.auto_filter(sheet) {
            f.range = self.filter_rows(&f)?;
            self.apply_filter(&f)?;
        }
        Ok(())
    }

    /// Hides the data rows that fail a criterion and shows the others.
    fn apply_filter(&mut self, f: &AutoFilter) -> Result<()> {
        let s = f.range.sheet;
        for row in f.range.first_row + 1..=f.range.last_row {
            let mut hide = false;
            for (&col, texts) in &f.hidden {
                if texts.contains(&self.filter_text(s, row, col)?) {
                    hide = true;
                    break;
                }
            }
            let now = self
                .model()
                .is_row_hidden(s, row as i32)
                .map_err(EngineError::Engine)?;
            if now != hide {
                self.set_hidden(s, crate::Axis::Rows, row, row, hide)?;
            }
        }
        Ok(())
    }

    /// Loads a filter read from the file: `shown` lists, per column, the texts Excel shows
    /// (other texts are hidden). Not an undo step.
    pub fn load_auto_filter(
        &mut self,
        sheet: u32,
        range: CellRange,
        shown: &[(u32, Vec<String>)],
    ) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        let mut f = AutoFilter {
            range: CellRange { sheet, ..range },
            hidden: BTreeMap::new(),
        };
        self.filters.insert(id, f.clone());
        for (col, keep) in shown {
            let keep: BTreeSet<&str> = keep.iter().map(|s| s.trim()).collect();
            let hidden: BTreeSet<String> = self
                .filter_values(sheet, *col)?
                .into_iter()
                .map(|v| v.text)
                .filter(|t| !keep.contains(t.as_str()))
                .collect();
            if !hidden.is_empty() {
                f.hidden.insert(*col, hidden);
            }
        }
        self.filters.insert(id, f);
        Ok(())
    }

    /// Keeps the filter on the same cells after inserting (`delta` > 0) or deleting
    /// (`delta` < 0) rows/columns at `at`. Deleting the header row removes the filter.
    pub(crate) fn shift_filter(&mut self, sheet: u32, axis: crate::Axis, at: u32, delta: i64) -> Result<()> {
        let Some(mut f) = self.auto_filter(sheet) else {
            return Ok(());
        };
        // Position after the change of index i, or None if it was deleted.
        let moved = |i: u32| -> Option<u32> {
            let (i, at) = (i as i64, at as i64);
            if i < at {
                Some(i as u32)
            } else if delta < 0 && i < at - delta {
                None
            } else {
                Some((i + delta) as u32)
            }
        };
        // New span of first..=last: deleted ends shrink inward.
        let span = |first: u32, last: u32| -> Option<(u32, u32)> {
            let a = (first..=last).find_map(moved)?;
            let b = (first..=last).rev().find_map(moved)?;
            Some((a, b))
        };
        let new = match axis {
            crate::Axis::Rows => {
                let header = moved(f.range.first_row);
                match (header, span(f.range.first_row, f.range.last_row)) {
                    (Some(h), Some((_, last))) => {
                        // Rows inserted right under the header join the filter.
                        f.range.first_row = h;
                        f.range.last_row = last;
                        Some(f)
                    }
                    _ => None,
                }
            }
            crate::Axis::Columns => match span(f.range.first_col, f.range.last_col) {
                Some((a, b)) => {
                    f.range.first_col = a;
                    f.range.last_col = b;
                    f.hidden = std::mem::take(&mut f.hidden)
                        .into_iter()
                        .filter_map(|(c, h)| moved(c).map(|c| (c, h)))
                        .collect();
                    Some(f)
                }
                None => None,
            },
        };
        self.put_filter(sheet, new)
    }
}
