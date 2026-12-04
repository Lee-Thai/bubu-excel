//! Find and Replace over cells, with or without case and Vietnamese diacritics
//! (bubu-vi). Searching "formulas" looks at what was typed (the formula, or
//! the value as entered); searching "values" looks at the text shown.
//! Replacing always works on what was typed, like Excel.

use bubu_model::{CellAddr, CellValue};
use bubu_vi::{find_all, replace_all, same_text, MatchOptions};
use ironcalc::base::cell::CellValue as IcValue;

use crate::{Engine, EngineError, Result};

/// What Find and Replace compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FindOptions {
    pub match_case: bool,
    /// "đức" and "duc" differ.
    pub match_marks: bool,
    /// The whole cell must equal the text sought.
    pub whole_cell: bool,
    /// Look at what was typed (formulas) rather than the text shown.
    pub in_formulas: bool,
}

impl FindOptions {
    fn matching(&self) -> MatchOptions {
        MatchOptions {
            case: self.match_case,
            marks: self.match_marks,
        }
    }
}

/// What Replace did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Replaced {
    pub cells: usize,
    /// Cells left alone because the new formula would not be valid.
    pub skipped: usize,
}

impl Engine {
    /// What was typed into a cell: its formula, or its value as entered.
    pub fn typed_text(&self, addr: CellAddr) -> Result<String> {
        if let Some(f) = self.formula(addr)? {
            return Ok(f);
        }
        Ok(match self.value(addr)? {
            CellValue::Empty => String::new(),
            CellValue::Number(n) => n.to_string(),
            CellValue::Bool(b) => if b { "TRUE" } else { "FALSE" }.into(),
            CellValue::Text(t) => t,
            CellValue::Error(e) => e.code().into(),
        })
    }

    fn searched_text(&self, addr: CellAddr, opts: &FindOptions) -> Result<String> {
        if opts.in_formulas {
            self.typed_text(addr)
        } else {
            Ok(self.cell_display(addr)?.text.replace(crate::FILL_MARK, ""))
        }
    }

    fn cell_matches(&self, addr: CellAddr, query: &str, opts: &FindOptions) -> Result<bool> {
        let text = self.searched_text(addr, opts)?;
        Ok(if opts.whole_cell {
            same_text(&text, query, opts.matching())
        } else {
            !find_all(&text, query, opts.matching()).is_empty()
        })
    }

    /// The cells of `sheets` that hold `query`, by sheet, then row, then column.
    pub fn find_cells(&self, sheets: &[u32], query: &str, opts: &FindOptions) -> Result<Vec<CellAddr>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for addr in self.cells() {
            if sheets.contains(&addr.sheet) && self.cell_matches(addr, query, opts)? {
                out.push(addr);
            }
        }
        out.sort_by_key(|a| (sheets.iter().position(|&s| s == a.sheet), a.row, a.col));
        Ok(out)
    }

    /// What `addr` becomes when `query` is replaced by `with`, or None if
    /// nothing changes. Text stays text ("KH001" → "001" is not the number 1).
    fn replaced_input(
        &self,
        addr: CellAddr,
        query: &str,
        with: &str,
        opts: &FindOptions,
    ) -> Result<Option<String>> {
        let typed = self.typed_text(addr)?;
        let new = if opts.whole_cell {
            if !same_text(&typed, query, opts.matching()) {
                return Ok(None);
            }
            with.to_string()
        } else {
            replace_all(&typed, query, with, opts.matching())
        };
        if new == typed {
            return Ok(None);
        }
        let was_text = matches!(self.value(addr)?, CellValue::Text(_)) && self.formula(addr)?.is_none();
        let reads_as_text =
            matches!(self.model().user_input_value(&new), IcValue::String(ref s) if *s == new);
        Ok(Some(if was_text && !new.is_empty() && !reads_as_text {
            format!("'{new}")
        } else {
            new
        }))
    }

    /// Replaces `query` by `with` in what was typed into `cells`, as one undo step.
    /// Call `recalculate_changed` afterwards.
    pub fn replace_in(
        &mut self,
        cells: &[CellAddr],
        query: &str,
        with: &str,
        opts: &FindOptions,
    ) -> Result<Replaced> {
        if query.is_empty() {
            return Ok(Replaced::default());
        }
        let mut edits = Vec::new();
        let mut done = Replaced::default();
        for &addr in cells {
            let Some(input) = self.replaced_input(addr, query, with, opts)? else {
                continue;
            };
            if input.starts_with('=') && self.check_input(addr, &input).is_some() {
                done.skipped += 1;
                continue;
            }
            edits.push((addr, input));
        }
        self.grouped(|e| {
            for (addr, input) in &edits {
                if input.is_empty() {
                    e.clear_range(&bubu_model::CellRange::new(
                        addr.sheet, addr.row, addr.col, addr.row, addr.col,
                    ))?;
                } else {
                    e.set_input(*addr, input)?;
                }
            }
            Ok::<_, EngineError>(())
        })?;
        done.cells = edits.len();
        Ok(done)
    }
}
