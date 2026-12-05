//! Building a workbook from cells read elsewhere (old .xls files, see
//! bubu-xlsx). Nothing here is an undo step: the result is a freshly opened file.

use bubu_model::CellAddr;
use ironcalc::base::expressions::types::Area;
use ironcalc::base::Model;

use crate::{Engine, EngineError, Result, LANGUAGE, LOCALE, TIMEZONE};

/// One cell to put in: what would be typed, and the number format if it needs one (dates).
#[derive(Debug, Clone, PartialEq)]
pub struct ImportCell {
    pub row: u32,
    pub col: u32,
    /// A value as typed, or a formula starting with "=".
    pub input: String,
    /// What to put instead if `input` is a formula the engine cannot read.
    pub fallback: Option<String>,
    pub num_fmt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportSheet {
    pub name: String,
    pub cells: Vec<ImportCell>,
    /// Merged areas: (first row, first col, last row, last col), 1-based.
    pub merged: Vec<(u32, u32, u32, u32)>,
}

/// What could not be brought over as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImportReport {
    /// Formulas the engine could not read, kept as their last value.
    pub formulas_as_values: usize,
}

impl Engine {
    /// A workbook holding `sheets` (at least one is created). Call `recalculate` afterwards.
    pub fn import(sheets: &[ImportSheet]) -> Result<(Engine, ImportReport)> {
        let mut model = Model::new_empty("Book1", LOCALE, TIMEZONE, LANGUAGE).map_err(EngineError::Engine)?;
        for (i, sheet) in sheets.iter().enumerate() {
            let name = sheet_name(&sheet.name, i);
            let named = if i == 0 {
                model.rename_sheet_by_index(0, &name)
            } else {
                model.add_sheet(&name)
            };
            if named.is_err() {
                // Invalid or repeated name: keep a generated one.
                let fallback = format!("Sheet{}", i + 1);
                if i == 0 {
                    model
                        .rename_sheet_by_index(0, &fallback)
                        .map_err(EngineError::Engine)?;
                } else {
                    model.add_sheet(&fallback).map_err(EngineError::Engine)?;
                }
            }
        }
        let mut engine = Engine::wrap(model);
        let mut report = ImportReport::default();
        for (i, sheet) in sheets.iter().enumerate() {
            let s = i as u32;
            for cell in &sheet.cells {
                let addr = CellAddr::new(s, cell.row, cell.col);
                let mut input = cell.input.clone();
                if input.starts_with('=') && engine.check_input(addr, &input).is_some() {
                    report.formulas_as_values += 1;
                    input = cell.fallback.clone().unwrap_or_default();
                }
                let (r, c) = (cell.row as i32, cell.col as i32);
                engine
                    .model_mut()
                    .set_user_input(s, r, c, input)
                    .map_err(EngineError::Engine)?;
                if let Some(fmt) = &cell.num_fmt {
                    let model = engine.model_mut();
                    let mut style = model.get_style_for_cell(s, r, c).map_err(EngineError::Engine)?;
                    style.num_fmt = fmt.clone();
                    model
                        .set_cell_style(s, r, c, &style)
                        .map_err(EngineError::Engine)?;
                }
            }
            for &(r1, c1, r2, c2) in &sheet.merged {
                let area = Area {
                    sheet: s,
                    row: r1 as i32,
                    column: c1 as i32,
                    width: (c2 - c1 + 1) as i32,
                    height: (r2 - r1 + 1) as i32,
                };
                // A merge Excel allowed but IronCalc refuses (e.g. several values) is skipped.
                let _ = engine.model_mut().merge_cells(&area);
            }
        }
        engine.remember_sheet_names();
        Ok((engine, report))
    }
}

/// Excel sheet names: at most 31 characters, none of `[]:*?/\`.
fn sheet_name(name: &str, index: usize) -> String {
    let clean: String = name
        .chars()
        .filter(|c| !matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\'))
        .take(31)
        .collect();
    if clean.trim().is_empty() {
        format!("Sheet{}", index + 1)
    } else {
        clean
    }
}

#[cfg(test)]
mod tests {
    use bubu_model::CellValue;

    use super::*;

    fn cell(row: u32, col: u32, input: &str) -> ImportCell {
        ImportCell {
            row,
            col,
            input: input.into(),
            fallback: None,
            num_fmt: None,
        }
    }

    #[test]
    fn builds_sheets_values_formulas_and_dates() {
        let sheets = vec![
            ImportSheet {
                name: "Sổ cái".into(),
                cells: vec![
                    cell(1, 1, "Công ty Đức"),
                    cell(2, 1, "1500"),
                    ImportCell {
                        num_fmt: Some("dd/mm/yyyy".into()),
                        ..cell(3, 1, "46000")
                    },
                    cell(4, 1, "=A2*2"),
                    ImportCell {
                        fallback: Some("7".into()),
                        ..cell(5, 1, "=A2+")
                    },
                ],
                merged: vec![(1, 1, 1, 3)],
            },
            ImportSheet {
                name: "Sổ cái".into(),
                cells: vec![cell(1, 1, "='Sổ cái'!A2")],
                merged: vec![],
            },
        ];
        let (mut e, report) = Engine::import(&sheets).unwrap();
        e.recalculate();
        assert_eq!(report.formulas_as_values, 1);
        assert_eq!(e.sheet_names(), vec!["Sổ cái".to_string(), "Sheet2".to_string()]);
        assert_eq!(
            e.value(CellAddr::new(0, 4, 1)).unwrap(),
            CellValue::Number(3000.0)
        );
        assert_eq!(e.value(CellAddr::new(0, 5, 1)).unwrap(), CellValue::Number(7.0));
        assert_eq!(e.display_text(CellAddr::new(0, 3, 1)).unwrap(), "09/12/2025");
        assert_eq!(
            e.value(CellAddr::new(1, 1, 1)).unwrap(),
            CellValue::Number(1500.0)
        );
        assert_eq!(e.sheet_layout(0).unwrap().merged.len(), 1);
        assert!(!e.can_undo());
    }
}
