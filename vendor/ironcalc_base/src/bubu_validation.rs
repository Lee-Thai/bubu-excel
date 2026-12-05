//! Bubu patch 0010: what data validation needs from the model, which IronCalc
//! does not have (bubu-engine keeps the rules, docs/decisions/0017).

use crate::calc_result::CalcResult;
use crate::cell::CellValue;
use crate::expressions::token::get_error_by_name;
use crate::expressions::types::{CellReferenceIndex, CellReferenceRC};
use crate::formatter::format::parse_formatted_number;
use crate::model::Model;

/// What a validation formula gives.
#[derive(Debug, PartialEq)]
pub enum FormulaValue {
    /// A number, text, boolean, or None for an empty cell.
    Value(CellValue),
    /// A reference: (sheet, first row, first column, last row, last column).
    Range(u32, i32, i32, i32, i32),
    /// An error, by name ("#N/A"), or an array (not used by validation).
    Error(String),
}

impl Model<'_> {
    /// The value `set_user_input` would store for `input`, without storing it.
    /// Formulas are not looked at: `input` must not start with "=". An error
    /// name ("#N/A") is returned as its text.
    pub fn user_input_value(&self, input: &str) -> CellValue {
        if input.is_empty() {
            return CellValue::None;
        }
        if let Some(text) = input.strip_prefix('\'') {
            return CellValue::String(text.to_string());
        }
        let mut currencies = vec!["$", "€"];
        let currency = &self.locale.currency.symbol;
        if !currencies.iter().any(|e| e == currency) {
            currencies.push(currency);
        }
        if let Ok((v, _)) = parse_formatted_number(input, &currencies, self.locale) {
            return CellValue::Number(v);
        }
        if let Ok(b) = input.to_lowercase().parse::<bool>() {
            return CellValue::Boolean(b);
        }
        let upper = input.to_uppercase();
        if get_error_by_name(&upper, self.language).is_some() {
            return CellValue::String(upper);
        }
        CellValue::String(input.to_string())
    }

    /// Evaluates `formula` (English, with or without "=") written relative to
    /// (`anchor_row`, `anchor_column`) as if it were in (`row`, `column`) of
    /// `sheet`, without writing anything. A reference gives a Range.
    pub fn evaluate_formula_at(
        &mut self,
        sheet: u32,
        anchor_row: i32,
        anchor_column: i32,
        formula: &str,
        row: i32,
        column: i32,
    ) -> FormulaValue {
        let body = formula.trim().strip_prefix('=').unwrap_or(formula.trim());
        let origin = CellReferenceIndex { sheet, row, column };
        let Some(name) = self.workbook.worksheets.get(sheet as usize).map(|w| w.get_name()) else {
            return FormulaValue::Error("#REF!".to_string());
        };
        let anchor = CellReferenceRC {
            sheet: name,
            row: anchor_row,
            column: anchor_column,
        };
        let node = self.parse_internal_formula(body, &anchor);
        match self.evaluate_node_in_context(&node, origin) {
            CalcResult::Number(n) => FormulaValue::Value(CellValue::Number(n)),
            CalcResult::String(s) => FormulaValue::Value(CellValue::String(s)),
            CalcResult::Boolean(b) => FormulaValue::Value(CellValue::Boolean(b)),
            CalcResult::EmptyCell | CalcResult::EmptyArg => FormulaValue::Value(CellValue::None),
            CalcResult::Range { left, right } => {
                FormulaValue::Range(left.sheet, left.row, left.column, right.row, right.column)
            }
            CalcResult::Error { error, .. } => FormulaValue::Error(error.to_string()),
            _ => FormulaValue::Error("#VALUE!".to_string()),
        }
    }
}
