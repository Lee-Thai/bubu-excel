//! Data validation. IronCalc has none: the rules live here, by sheet id, are
//! read from and written to the file by bubu-xlsx, follow inserted and deleted
//! rows/columns, and are part of undo like the AutoFilter (tags, filter.rs).
//! See docs/decisions/0017.

use bubu_model::{
    list_items, value_to_xlsx, CellAddr, CellRange, CellValue, CompareOp, Invalid, Validation, ValidationKind,
};
use ironcalc::base::cell::CellValue as IcValue;
use ironcalc::base::FormulaValue;

use crate::sqref::{self, Area};
use crate::{Axis, Engine, EngineError, Result};

/// A validation change recorded in an undo step: (sheet id, before, after).
pub(crate) type ValidationStep = (u32, Vec<Validation>, Vec<Validation>);

/// An item of a drop-down list: the text shown, and what to type to enter it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub text: String,
    pub input: String,
}

fn compare(op: CompareOp, v: f64, a: f64, b: Option<f64>) -> bool {
    let (lo, hi) = match b {
        Some(b) => (a.min(b), a.max(b)),
        None => (a, a),
    };
    match op {
        CompareOp::Greater => v > a,
        CompareOp::GreaterOrEqual => v >= a,
        CompareOp::Less => v < a,
        CompareOp::LessOrEqual => v <= a,
        CompareOp::Equal => v == a,
        CompareOp::NotEqual => v != a,
        CompareOp::Between => v >= lo && v <= hi,
        CompareOp::NotBetween => v < lo || v > hi,
    }
}

/// How list items compare: numbers by value, text ignoring case.
fn list_key(v: &IcValue) -> String {
    match v {
        IcValue::Number(n) => format!("n{n}"),
        IcValue::Boolean(b) => format!("b{b}"),
        IcValue::String(s) => format!("s{}", s.to_lowercase()),
        IcValue::None => String::new(),
    }
}

fn two_bounds(op: CompareOp) -> bool {
    matches!(op, CompareOp::Between | CompareOp::NotBetween)
}

/// A rule's value as a formula, or an error saying what is wrong with it.
fn formula_of(kind: ValidationKind, value: &str, what: &str) -> Result<String> {
    value_to_xlsx(kind, value).ok_or_else(|| {
        EngineError::Engine(match kind {
            ValidationKind::Date => format!("{what}: cần ngày dạng dd/mm/yyyy hoặc công thức"),
            ValidationKind::Time => format!("{what}: cần giờ dạng hh:mm hoặc công thức"),
            ValidationKind::List => "danh sách trống".to_string(),
            _ => format!("{what}: cần một số hoặc công thức"),
        })
    })
}

/// Checks that a rule can be used: its values read, its range is valid.
fn checked(v: &Validation) -> Result<()> {
    if sqref::parse(&v.range).is_empty() {
        return Err(EngineError::Engine(format!("vùng không hợp lệ: {}", v.range)));
    }
    match v.kind {
        ValidationKind::Any => {}
        ValidationKind::List | ValidationKind::Custom => {
            formula_of(v.kind, &v.value1, "giá trị")?;
        }
        _ => {
            formula_of(v.kind, &v.value1, "giá trị")?;
            if two_bounds(v.op) {
                formula_of(v.kind, &v.value2, "giá trị thứ hai")?;
            }
        }
    }
    Ok(())
}

impl Engine {
    fn validations_of(&self, sheet: u32) -> Result<Vec<Validation>> {
        let id = self.sheet_id(sheet)?;
        Ok(self.validations.get(&id).cloned().unwrap_or_default())
    }

    /// The validation rules of a sheet.
    pub fn validations(&self, sheet: u32) -> Vec<Validation> {
        self.validations_of(sheet).unwrap_or_default()
    }

    /// The rule that applies to a cell, if any.
    pub fn validation_at(&self, addr: CellAddr) -> Option<Validation> {
        self.validations(addr.sheet)
            .into_iter()
            .find(|v| sqref::contains(&sqref::parse(&v.range), addr.row, addr.col))
    }

    /// Replaces the rules of a sheet, recorded in the current undo step.
    fn put_validations(&mut self, sheet: u32, after: Vec<Validation>) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        let before = self.validations.get(&id).cloned().unwrap_or_default();
        if before == after {
            return Ok(());
        }
        self.next_tag += 1;
        let tag = self.next_tag;
        self.validation_steps.insert(tag, (id, before, after.clone()));
        self.user.push_tag(tag);
        self.restore_validations(id, after);
        Ok(())
    }

    pub(crate) fn restore_validations(&mut self, id: u32, rules: Vec<Validation>) {
        if rules.is_empty() {
            self.validations.remove(&id);
        } else {
            self.validations.insert(id, rules);
        }
    }

    /// Undo (`undo` true) or redo of the validation changes tagged in a step.
    pub(crate) fn replay_validation_tags(&mut self, tags: &[u64], undo: bool) {
        let ordered: Vec<u64> = if undo {
            tags.iter().rev().copied().collect()
        } else {
            tags.to_vec()
        };
        for tag in ordered {
            if let Some((id, before, after)) = self.validation_steps.get(&tag).cloned() {
                self.restore_validations(id, if undo { before } else { after });
            }
        }
    }

    /// Sets the rule of the cells of `ranges` (all on one sheet), or removes
    /// it with None, as one undo step. Other rules lose these cells.
    pub fn set_validation(&mut self, ranges: &[CellRange], rule: Option<&Validation>) -> Result<()> {
        let Some(sheet) = ranges.first().map(|r| r.sheet) else {
            return Ok(());
        };
        let cuts: Vec<Area> = ranges
            .iter()
            .map(|r| {
                (
                    r.first_row,
                    r.first_col,
                    r.last_row.min(1_048_576),
                    r.last_col.min(16_384),
                )
            })
            .collect();
        let mut rules: Vec<Validation> = self
            .validations_of(sheet)?
            .into_iter()
            .filter_map(|mut v| {
                let left = sqref::subtract(&sqref::parse(&v.range), &cuts);
                (!left.is_empty()).then(|| {
                    v.range = sqref::format(&left);
                    v
                })
            })
            .collect();
        if let Some(rule) = rule {
            let rule = Validation {
                range: sqref::format(&cuts),
                ..rule.clone()
            };
            checked(&rule)?;
            rules.push(rule);
        }
        self.grouped(|e| e.put_validations(sheet, rules))
    }

    /// Rules read from a file. Not an undo step; rules that cannot be read are dropped.
    pub fn load_validations(&mut self, sheet: u32, rules: Vec<Validation>) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        let rules = rules.into_iter().filter(|v| checked(v).is_ok()).collect();
        self.restore_validations(id, rules);
        Ok(())
    }

    /// Keeps the rules on the same cells after inserting or deleting rows/columns.
    pub(crate) fn shift_validations(&mut self, sheet: u32, axis: Axis, at: u32, delta: i64) -> Result<()> {
        let rules = self
            .validations_of(sheet)?
            .into_iter()
            .filter_map(|mut v| {
                let areas = sqref::shift(&sqref::parse(&v.range), axis, at, delta);
                (!areas.is_empty()).then(|| {
                    v.range = sqref::format(&areas);
                    v
                })
            })
            .collect();
        self.put_validations(sheet, rules)
    }

    /// The value of a rule's formula `value` at `addr`, relative to the rule's top-left cell.
    fn rule_value(&mut self, rule: &Validation, value: &str, addr: CellAddr) -> FormulaValue {
        let Some(formula) = value_to_xlsx(rule.kind, value) else {
            return FormulaValue::Error("#VALUE!".into());
        };
        let areas = sqref::parse(&rule.range);
        let anchor_row = areas.iter().map(|a| a.0).min().unwrap_or(addr.row);
        let anchor_col = areas.iter().map(|a| a.1).min().unwrap_or(addr.col);
        self.model_mut().evaluate_formula_at(
            addr.sheet,
            anchor_row as i32,
            anchor_col as i32,
            &formula,
            addr.row as i32,
            addr.col as i32,
        )
    }

    fn rule_number(&mut self, rule: &Validation, value: &str, addr: CellAddr) -> Option<f64> {
        match self.rule_value(rule, value, addr) {
            FormulaValue::Value(IcValue::Number(n)) => Some(n),
            _ => None,
        }
    }

    /// The items of a list rule, in order, without blanks or repeats.
    fn list_of(&mut self, rule: &Validation, addr: CellAddr) -> Vec<ListItem> {
        let mut items: Vec<ListItem> = Vec::new();
        if !rule.value1.trim_start().starts_with('=') {
            // Items are entered as if typed: "1" is the number 1.
            for text in list_items(&rule.value1) {
                items.push(ListItem {
                    input: text.clone(),
                    text,
                });
            }
        } else {
            match self.rule_value(rule, &rule.value1, addr) {
                FormulaValue::Range(sheet, r1, c1, r2, c2) => {
                    // A whole column only holds values down to the used area.
                    let (max_row, _) = self.used_extent(sheet).unwrap_or((1, 1));
                    let r2 = (r2 as u32).min(max_row.max(r1 as u32));
                    for row in r1 as u32..=r2 {
                        for col in c1 as u32..=c2 as u32 {
                            let cell = CellAddr::new(sheet, row, col);
                            let (Ok(value), Ok(display)) = (self.value(cell), self.cell_display(cell)) else {
                                continue;
                            };
                            let input = match value {
                                CellValue::Empty => continue,
                                CellValue::Number(n) => n.to_string(),
                                CellValue::Bool(b) => if b { "TRUE" } else { "FALSE" }.to_string(),
                                CellValue::Text(t) if t.is_empty() => continue,
                                CellValue::Text(t) => self.input_for_text(&t),
                                CellValue::Error(e) => e.code().to_string(),
                            };
                            items.push(ListItem {
                                text: display.text.replace(crate::FILL_MARK, ""),
                                input,
                            });
                        }
                    }
                }
                FormulaValue::Value(IcValue::String(s)) => {
                    for text in list_items(&s) {
                        items.push(ListItem {
                            input: text.clone(),
                            text,
                        });
                    }
                }
                _ => {}
            }
        }
        let mut seen = std::collections::HashSet::new();
        items.retain(|i| seen.insert(i.input.clone()));
        items
    }

    /// What to type so that the cell holds the text `t` (a quote keeps "001" as text).
    fn input_for_text(&self, t: &str) -> String {
        match self.model().user_input_value(t) {
            IcValue::String(s) if s == t && !t.starts_with('=') && !t.starts_with('\'') => t.to_string(),
            _ => format!("'{t}"),
        }
    }

    /// The drop-down of a cell: the items of its list rule, if it shows a ▾.
    pub fn validation_list(&mut self, addr: CellAddr) -> Option<Vec<ListItem>> {
        let rule = self.validation_at(addr)?;
        if rule.kind != ValidationKind::List || !rule.dropdown {
            return None;
        }
        Some(self.list_of(&rule, addr))
    }

    /// Whether `value` may go into `addr` under `rule` (Custom rules are checked
    /// once the value is in the cell, see `check_written`).
    fn accepts(&mut self, rule: &Validation, addr: CellAddr, value: &IcValue, typed: &str) -> bool {
        if matches!(value, IcValue::None) {
            return rule.allow_blank;
        }
        let number = match value {
            IcValue::Number(n) => Some(*n),
            _ => None,
        };
        let bounds = |e: &mut Self| -> Option<(f64, Option<f64>)> {
            let a = e.rule_number(rule, &rule.value1, addr)?;
            let b = if two_bounds(rule.op) {
                Some(e.rule_number(rule, &rule.value2, addr)?)
            } else {
                None
            };
            Some((a, b))
        };
        match rule.kind {
            ValidationKind::Any | ValidationKind::Custom => true,
            ValidationKind::List => {
                let wanted = list_key(value);
                let items = self.list_of(rule, addr);
                items
                    .iter()
                    .any(|item| list_key(&self.model().user_input_value(&item.input)) == wanted)
            }
            ValidationKind::TextLength => {
                let len = typed.chars().count() as f64;
                bounds(self).is_some_and(|(a, b)| compare(rule.op, len, a, b))
            }
            ValidationKind::Whole => match (number, bounds(self)) {
                (Some(n), Some((a, b))) => n.fract() == 0.0 && compare(rule.op, n, a, b),
                _ => false,
            },
            ValidationKind::Decimal | ValidationKind::Date => match (number, bounds(self)) {
                (Some(n), Some((a, b))) => compare(rule.op, n, a, b),
                _ => false,
            },
            ValidationKind::Time => match (number, bounds(self)) {
                (Some(n), Some((a, b))) => compare(rule.op, n.fract(), a, b),
                _ => false,
            },
        }
    }

    fn invalid(rule: &Validation) -> Option<Invalid> {
        Some(Invalid {
            style: rule.error_style,
            title: rule.error_title.clone(),
            message: rule.error.clone(),
        })
    }

    /// Checks what the user typed into `addr` before it is written. Formulas
    /// and Custom rules are not checked here.
    pub fn check_validation(&mut self, addr: CellAddr, input: &str) -> Option<Invalid> {
        let rule = self.validation_at(addr)?;
        if !rule.show_error || input.starts_with('=') || rule.kind == ValidationKind::Custom {
            return None;
        }
        let value = self.model().user_input_value(input);
        if self.accepts(&rule, addr, &value, input) {
            None
        } else {
            Self::invalid(&rule)
        }
    }

    /// Checks a Custom rule once the value is in the cell (and recalculated):
    /// its formula must give TRUE. An empty cell passes when blanks are allowed.
    pub fn check_written(&mut self, addr: CellAddr) -> Option<Invalid> {
        let rule = self.validation_at(addr)?;
        if !rule.show_error || rule.kind != ValidationKind::Custom {
            return None;
        }
        if matches!(self.value(addr), Ok(CellValue::Empty)) && rule.allow_blank {
            return None;
        }
        let ok = match self.rule_value(&rule, &rule.value1, addr) {
            FormulaValue::Value(IcValue::Boolean(b)) => b,
            FormulaValue::Value(IcValue::Number(n)) => n != 0.0,
            _ => false,
        };
        if ok {
            None
        } else {
            Self::invalid(&rule)
        }
    }
}
