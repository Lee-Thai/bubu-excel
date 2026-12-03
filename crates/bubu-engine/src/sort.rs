//! Sorting rows of a range: Vietnamese alphabetical order for text (bubu-vi), Excel's
//! order across types (numbers < text < TRUE/FALSE < errors, blanks always last).

use std::cmp::Ordering;

use bubu_model::{CellAddr, CellRange, CellValue};
use ironcalc::base::types::Style;

use crate::{Engine, EngineError, Result};

/// A sort key: a column of the sheet and the direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortBy {
    pub col: u32,
    pub descending: bool,
}

/// Sort key of one cell.
enum Key {
    Number(f64),
    Text(bubu_vi::SortKey),
    Bool(bool),
    Error(String),
    Empty,
}

impl Key {
    fn of(v: CellValue) -> Self {
        match v {
            CellValue::Empty => Key::Empty,
            CellValue::Number(n) => Key::Number(n),
            CellValue::Text(t) if t.trim().is_empty() => Key::Empty,
            CellValue::Text(t) => Key::Text(bubu_vi::sort_key(&t)),
            CellValue::Bool(b) => Key::Bool(b),
            CellValue::Error(e) => Key::Error(e.code().to_string()),
        }
    }

    fn rank(&self) -> u8 {
        match self {
            Key::Number(_) => 0,
            Key::Text(_) => 1,
            Key::Bool(_) => 2,
            Key::Error(_) => 3,
            Key::Empty => 4,
        }
    }

    fn cmp(&self, other: &Self, descending: bool) -> Ordering {
        let order = match (self, other) {
            // Blanks go last whatever the direction.
            (Key::Empty, Key::Empty) => return Ordering::Equal,
            (Key::Empty, _) => return Ordering::Greater,
            (_, Key::Empty) => return Ordering::Less,
            (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
            (Key::Text(a), Key::Text(b)) => a.cmp(b),
            (Key::Bool(a), Key::Bool(b)) => a.cmp(b),
            (Key::Error(a), Key::Error(b)) => a.cmp(b),
            _ => self.rank().cmp(&other.rank()),
        };
        if descending {
            order.reverse()
        } else {
            order
        }
    }
}

impl Engine {
    /// Sorts the rows of `range` by `by` (first key first), as one undo step. Ties keep
    /// their order. Formulas move with their row (relative references follow, like Excel).
    pub fn sort_range(&mut self, range: &CellRange, by: &[SortBy]) -> Result<()> {
        if by.is_empty() || range.first_row >= range.last_row {
            return Ok(());
        }
        if self.merged_in(range)? {
            return Err(EngineError::Engine("không sắp xếp được vùng có ô gộp".into()));
        }
        let rows: Vec<u32> = (range.first_row..=range.last_row).collect();
        let mut keys = Vec::with_capacity(rows.len());
        for &row in &rows {
            let mut k = Vec::with_capacity(by.len());
            for b in by {
                k.push(Key::of(self.value(CellAddr::new(range.sheet, row, b.col))?));
            }
            keys.push(k);
        }
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by(|&a, &b| {
            by.iter()
                .enumerate()
                .map(|(i, s)| keys[a][i].cmp(&keys[b][i], s.descending))
                .find(|o| o.is_ne())
                .unwrap_or(Ordering::Equal)
        });
        if order.iter().enumerate().all(|(i, &o)| i == o) {
            return Ok(());
        }
        self.grouped(|e| e.move_rows(range, &order))
    }

    /// Rewrites `range` so that its row i holds what row `order[i]` held.
    fn move_rows(&mut self, range: &CellRange, order: &[usize]) -> Result<()> {
        let sheet = range.sheet;
        let clip = self
            .user
            .copy_area(&Self::area(range))
            .map_err(EngineError::Engine)?;
        let mut cells: Vec<Vec<(String, Style)>> = Vec::with_capacity(order.len());
        for row in range.first_row..=range.last_row {
            let mut line = Vec::new();
            for col in range.first_col..=range.last_col {
                line.push(match clip.cell(row as i32, col as i32) {
                    Some((content, style)) => (content.to_string(), style.clone()),
                    None => (String::new(), self.raw_style(sheet, row, col)?),
                });
            }
            cells.push(line);
        }
        let mut styles = Vec::new();
        for (i, &from) in order.iter().enumerate() {
            if i == from {
                continue;
            }
            let (src, dst) = (range.first_row + from as u32, range.first_row + i as u32);
            for (j, (content, style)) in cells[from].iter().enumerate() {
                let col = range.first_col + j as u32;
                let input = if content.starts_with('=') {
                    self.user
                        .shift_formula(content, sheet, (src as i32, col as i32), (dst as i32, col as i32))
                        .map_err(EngineError::Engine)?
                } else {
                    content.clone()
                };
                let addr = CellAddr::new(sheet, dst, col);
                if input.is_empty() {
                    self.clear_range(&CellRange::new(sheet, dst, col, dst, col))?;
                } else {
                    self.set_input(addr, &input)?;
                }
                styles.push((sheet, dst as i32, col as i32, style.clone()));
            }
        }
        self.user.set_cells_style(&styles).map_err(EngineError::Engine)
    }

    fn raw_style(&self, sheet: u32, row: u32, col: u32) -> Result<Style> {
        self.model()
            .get_style_for_cell(sheet, row as i32, col as i32)
            .map_err(EngineError::Engine)
    }

    fn merged_in(&self, range: &CellRange) -> Result<bool> {
        Ok(self.sheet_layout(range.sheet)?.merged.iter().any(|m| {
            m.first_row <= range.last_row
                && m.last_row >= range.first_row
                && m.first_col <= range.last_col
                && m.last_col >= range.first_col
        }))
    }

    fn is_blank(&self, sheet: u32, row: u32, col: u32) -> Result<bool> {
        Ok(match self.value(CellAddr::new(sheet, row, col))? {
            CellValue::Empty => true,
            CellValue::Text(t) => t.trim().is_empty(),
            _ => false,
        })
    }

    /// The block of filled cells around `addr` (Excel's "current region"): grows while a
    /// neighbouring row or column (diagonals included) has a filled cell.
    pub fn current_region(&self, addr: CellAddr) -> Result<CellRange> {
        let s = addr.sheet;
        let mut r = CellRange::new(s, addr.row, addr.col, addr.row, addr.col);
        loop {
            let up = r.first_row.saturating_sub(1).max(1);
            let down = r.last_row + 1;
            let left = r.first_col.saturating_sub(1).max(1);
            let right = r.last_col + 1;
            let row_has = |e: &Self, row: u32| -> Result<bool> {
                for c in left..=right {
                    if !e.is_blank(s, row, c)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            };
            let col_has = |e: &Self, col: u32| -> Result<bool> {
                for row in up..=down {
                    if !e.is_blank(s, row, col)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            };
            let mut grown = r;
            if up < r.first_row && row_has(self, up)? {
                grown.first_row = up;
            }
            if row_has(self, down)? {
                grown.last_row = down;
            }
            if left < r.first_col && col_has(self, left)? {
                grown.first_col = left;
            }
            if col_has(self, right)? {
                grown.last_col = right;
            }
            if grown == r {
                return Ok(r);
            }
            r = grown;
        }
    }

    /// Whether the first row of `region` looks like headers: all text, while some
    /// cell below in the same columns is not text.
    pub fn looks_like_header(&self, region: &CellRange) -> Result<bool> {
        if region.first_row >= region.last_row {
            return Ok(false);
        }
        let s = region.sheet;
        let mut all_text = true;
        for c in region.first_col..=region.last_col {
            if !matches!(
                self.value(CellAddr::new(s, region.first_row, c))?,
                CellValue::Text(_)
            ) {
                all_text = false;
            }
        }
        if !all_text {
            return Ok(false);
        }
        for r in region.first_row + 1..=region.last_row.min(region.first_row + 20) {
            for c in region.first_col..=region.last_col {
                if matches!(
                    self.value(CellAddr::new(s, r, c))?,
                    CellValue::Number(_) | CellValue::Bool(_)
                ) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The first cell of `range` holding something, by row.
    fn first_filled(&self, range: &CellRange) -> Result<Option<CellAddr>> {
        for addr in self.cells_in(range)? {
            if !self.is_blank(addr.sheet, addr.row, addr.col)? {
                return Ok(Some(addr));
            }
        }
        Ok(None)
    }

    /// Rows a sort or filter started from `selection` acts on, and whether the first is a
    /// header: the selection itself when it spans several columns; otherwise the AutoFilter
    /// when the cell is inside it, else the region around the cell (header guessed).
    pub fn data_region(&self, selection: &CellRange) -> Result<(CellRange, bool)> {
        let single = selection.first_row == selection.last_row && selection.first_col == selection.last_col;
        let one_col = selection.first_col == selection.last_col;
        if !single && !one_col {
            return Ok((*selection, false));
        }
        // A column (or part of one) is sorted with the rest of its table, as Excel
        // does by default: start from its first filled cell.
        let at = if single {
            CellAddr::new(selection.sheet, selection.first_row, selection.first_col)
        } else {
            let Some(at) = self.first_filled(selection)? else {
                return Ok((*selection, false));
            };
            if let Some(f) = self.auto_filter_extent(at.sheet)? {
                let rows = selection.first_row.max(f.first_row)..=selection.last_row.min(f.last_row);
                if (f.first_col..=f.last_col).contains(&at.col) && !rows.is_empty() {
                    return Ok((f, true));
                }
            }
            at
        };
        if let Some(f) = self.auto_filter_extent(at.sheet)? {
            if (f.first_row..=f.last_row).contains(&at.row) && (f.first_col..=f.last_col).contains(&at.col) {
                return Ok((f, true));
            }
        }
        let region = self.current_region(at)?;
        let header = self.looks_like_header(&region)?;
        Ok((region, header))
    }

    /// Sorts the data around the selection by column `col` (Data menu, ▾ list), one undo step.
    pub fn sort_selection(&mut self, selection: &CellRange, col: u32, descending: bool) -> Result<()> {
        let (mut region, header) = self.data_region(selection)?;
        if header {
            region.first_row += 1;
        }
        self.grouped(|e| {
            e.sort_range(&region, &[SortBy { col, descending }])?;
            // Rows hidden by the filter stay where they are: filter the moved rows again.
            e.reapply_filter(region.sheet)
        })
    }

    /// Turns the AutoFilter off if the sheet has one, else on over the data around the
    /// selection (its first row gets the ▾ buttons). One undo step.
    pub fn toggle_auto_filter(&mut self, selection: &CellRange) -> Result<()> {
        if self.auto_filter(selection.sheet).is_some() {
            return self.set_auto_filter(selection.sheet, None);
        }
        let (region, _) = self.data_region(selection)?;
        self.set_auto_filter(selection.sheet, Some(region))
    }
}
