//! Old Excel 97-2003 files (.xls): values, formulas, date formats and merged
//! cells are read with calamine and built into a fresh workbook. Other
//! formatting is lost (see docs/decisions/0018); saving writes an .xlsx.

use std::path::Path;

use bubu_engine::{Engine, ImportCell, ImportReport, ImportSheet};
use calamine::{Data, Reader, Xls};

/// Opens an .xls file. The engine is recalculated.
pub fn open_xls(path: &Path) -> Result<(Engine, ImportReport), String> {
    let mut book: Xls<_> = calamine::open_workbook(path).map_err(|e: calamine::XlsError| e.to_string())?;
    let names = book.sheet_names();
    let mut sheets = Vec::with_capacity(names.len());
    for name in &names {
        let values = book.worksheet_range(name).map_err(|e| e.to_string())?;
        let formulas = book.worksheet_formula(name).map_err(|e| e.to_string())?;
        let merged = book.merge_cells_by_sheet_name(name).unwrap_or_default();
        sheets.push(import_sheet(name, &values, &formulas, &merged));
    }
    let (mut engine, report) = Engine::import(&sheets).map_err(|e| e.to_string())?;
    engine.recalculate();
    Ok((engine, report))
}

fn import_sheet(
    name: &str,
    values: &calamine::Range<Data>,
    formulas: &calamine::Range<String>,
    merged: &[calamine::Dimensions],
) -> ImportSheet {
    let mut cells = Vec::new();
    for (r, c, value) in values.used_cells() {
        let (row, col) = absolute(values, r, c);
        let (input, num_fmt) = value_input(value);
        let formula = formulas.get_value((row, col)).filter(|f| !f.trim().is_empty());
        match formula {
            Some(f) => cells.push(ImportCell {
                row: row + 1,
                col: col + 1,
                input: if f.starts_with('=') {
                    f.clone()
                } else {
                    format!("={f}")
                },
                fallback: Some(input),
                num_fmt,
            }),
            None => cells.push(ImportCell {
                row: row + 1,
                col: col + 1,
                input,
                fallback: None,
                num_fmt,
            }),
        }
    }
    // Formulas whose cached value is empty are not in the value range.
    for (r, c, f) in formulas.used_cells() {
        let (row, col) = absolute(formulas, r, c);
        let has_value = values.get_value((row, col)).is_some_and(|v| *v != Data::Empty);
        if !has_value && !f.trim().is_empty() {
            let input = if f.starts_with('=') {
                f.clone()
            } else {
                format!("={f}")
            };
            cells.push(ImportCell {
                row: row + 1,
                col: col + 1,
                input,
                fallback: Some(String::new()),
                num_fmt: None,
            });
        }
    }
    ImportSheet {
        name: name.to_string(),
        cells,
        merged: merged
            .iter()
            .filter(|d| d.start != d.end)
            .map(|d| (d.start.0 + 1, d.start.1 + 1, d.end.0 + 1, d.end.1 + 1))
            .collect(),
    }
}

/// Absolute 0-based position of a cell given relative to the range start.
fn absolute<T: calamine::CellType>(range: &calamine::Range<T>, r: usize, c: usize) -> (u32, u32) {
    let (r0, c0) = range.start().unwrap_or((0, 0));
    (r0 + r as u32, c0 + c as u32)
}

/// What to type for a value, and the number format a date needs.
fn value_input(value: &Data) -> (String, Option<String>) {
    match value {
        Data::Int(i) => (i.to_string(), None),
        Data::Float(f) => (f.to_string(), None),
        Data::Bool(b) => (if *b { "TRUE" } else { "FALSE" }.to_string(), None),
        Data::String(s) => (text_input(s), None),
        Data::DateTime(d) => {
            let v = d.as_f64();
            let fmt = if d.is_duration() {
                "[h]:mm:ss"
            } else if v < 1.0 {
                "hh:mm:ss"
            } else if v.fract() != 0.0 {
                "dd/mm/yyyy hh:mm"
            } else {
                "dd/mm/yyyy"
            };
            (v.to_string(), Some(fmt.to_string()))
        }
        Data::DateTimeIso(s) | Data::DurationIso(s) => (text_input(s), None),
        Data::Error(e) => (e.to_string(), None),
        Data::Empty => (String::new(), None),
    }
}

/// Text typed so that it stays text (a leading quote keeps "001" or "=x" as written).
fn text_input(s: &str) -> String {
    let first = s.chars().next();
    let looks_typed = matches!(first, Some('=' | '+' | '-' | '\'' | '#' | '0'..='9' | '.'))
        || s.eq_ignore_ascii_case("true")
        || s.eq_ignore_ascii_case("false");
    if looks_typed {
        format!("'{s}")
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_text_as_text() {
        assert_eq!(text_input("Công ty"), "Công ty");
        assert_eq!(text_input("001"), "'001");
        assert_eq!(text_input("=A1"), "'=A1");
        assert_eq!(text_input("true"), "'true");
    }

    #[test]
    fn dates_get_a_format() {
        let d = calamine::ExcelDateTime::new(46000.0, calamine::ExcelDateTimeType::DateTime, false);
        assert_eq!(
            value_input(&Data::DateTime(d)),
            ("46000".into(), Some("dd/mm/yyyy".into()))
        );
        assert_eq!(value_input(&Data::Float(1.5)).0, "1.5");
    }

    #[test]
    fn builds_cells_from_values_and_formulas() {
        let mut values = calamine::Range::new((0, 0), (2, 1));
        values.set_value((0, 0), Data::String("Tiền".into()));
        values.set_value((1, 0), Data::Float(2.0));
        values.set_value((1, 1), Data::Float(4.0));
        let mut formulas = calamine::Range::new((1, 1), (2, 1));
        formulas.set_value((1, 1), "A2*2".to_string());
        formulas.set_value((2, 1), "B9&\"\"".to_string());
        let merged = [calamine::Dimensions::new((0, 0), (0, 1))];
        let sheet = import_sheet("S", &values, &formulas, &merged);
        let b2 = sheet.cells.iter().find(|c| (c.row, c.col) == (2, 2)).unwrap();
        assert_eq!(b2.input, "=A2*2");
        assert_eq!(b2.fallback.as_deref(), Some("4"));
        assert!(sheet
            .cells
            .iter()
            .any(|c| (c.row, c.col) == (3, 2) && c.input == "=B9&\"\""));
        assert_eq!(sheet.merged, vec![(1, 1, 1, 2)]);
        let (mut e, report) = Engine::import(&[sheet]).unwrap();
        e.recalculate();
        assert_eq!(report.formulas_as_values, 0);
        assert_eq!(e.display_text(bubu_model::CellAddr::new(0, 2, 2)).unwrap(), "4");
    }
}
