//! bubu-functions: the function test table. IronCalc implements the functions
//! (about 500); this crate lists, group by group, formulas on made-up data with
//! the result Excel gives, so that every function used is checked:
//! - by the tests of this crate, against the engine (runs everywhere, CI included);
//! - by `crates/bubu-cli/tests/functions_vs_libreoffice.rs`, against LibreOffice.
//!
//! Each group is one file (CLAUDE.md: one file per function group).

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellValue};

pub mod database;
pub mod date;
pub mod dynamic;
pub mod engineering;
pub mod financial;
pub mod info;
pub mod logical;
pub mod lookup;
pub mod math;
pub mod statistical;
pub mod text;

/// One formula and the result Excel gives.
#[derive(Debug, Clone, Copy)]
pub struct Case {
    pub formula: &'static str,
    /// Excel's result: `"text"` in quotes, `#N/A`-style errors, `TRUE`/`FALSE`, or a number.
    pub excel: &'static str,
    /// False when LibreOffice is known to give something else (the reason is
    /// in a comment next to the case): the case is left out of the comparison.
    pub same_in_libreoffice: bool,
}

/// A case LibreOffice computes the same way as Excel.
pub const fn c(formula: &'static str, excel: &'static str) -> Case {
    Case {
        formula,
        excel,
        same_in_libreoffice: true,
    }
}

/// A case where LibreOffice gives a different result from Excel.
pub const fn lo_differs(formula: &'static str, excel: &'static str) -> Case {
    Case {
        formula,
        excel,
        same_in_libreoffice: false,
    }
}

/// Every group with its cases.
pub fn groups() -> Vec<(&'static str, &'static [Case])> {
    vec![
        ("logical", logical::CASES),
        ("math", math::CASES),
        ("text", text::CASES),
        ("date", date::CASES),
        ("info", info::CASES),
        ("lookup", lookup::CASES),
        ("statistical", statistical::CASES),
        ("financial", financial::CASES),
        ("engineering", engineering::CASES),
        ("database", database::CASES),
        ("dynamic", dynamic::CASES),
    ]
}

/// A value of the made-up data the formulas read.
#[derive(Debug, Clone, Copy)]
pub enum Data {
    Number(f64),
    Text(&'static str),
}

/// The made-up data, on the first sheet: (row, column, value), rows and columns from 1.
/// A1:A10 numbers, B1:B10 numbers with decimals and negatives, C1:C10 fruit names,
/// D1:D10 dates (2024-01-01 then the first of each month), H1:J7 a small table with
/// headers for the database functions, L1:L2 a criteria range for it.
pub fn data() -> Vec<(u32, u32, Data)> {
    use Data::{Number as N, Text as T};
    let a = [3.0, 7.0, 2.0, 9.0, 4.0, 6.0, 1.0, 8.0, 5.0, 10.0];
    let b = [2.5, -1.0, 4.0, 0.0, 3.5, 12.0, 7.0, -2.25, 6.0, 1.5];
    let c = [
        "táo", "cam", "táo", "chuối", "cam", "táo", "nho", "chuối", "cam", "táo",
    ];
    let d = [
        45292.0, 45323.0, 45352.0, 45383.0, 45413.0, 45444.0, 45474.0, 45505.0, 45536.0, 45566.0,
    ];
    let mut out = Vec::new();
    for i in 0..10 {
        let row = i as u32 + 1;
        out.push((row, 1, N(a[i])));
        out.push((row, 2, N(b[i])));
        out.push((row, 3, T(c[i])));
        out.push((row, 4, N(d[i])));
    }
    let table: [(&str, &str, f64); 7] = [
        ("Loại", "Vùng", 0.0),
        ("táo", "Bắc", 10.0),
        ("cam", "Nam", 25.0),
        ("táo", "Nam", 15.0),
        ("nho", "Bắc", 40.0),
        ("táo", "Bắc", 5.0),
        ("cam", "Bắc", 30.0),
    ];
    for (i, (kind, region, amount)) in table.iter().enumerate() {
        let row = i as u32 + 1;
        out.push((row, 8, T(kind)));
        out.push((row, 9, T(region)));
        out.push((row, 10, if row == 1 { T("Tiền") } else { N(*amount) }));
    }
    out.push((1, 12, T("Loại")));
    out.push((2, 12, T("táo")));
    out
}

/// Column the formulas go in (F), one per row from row 1.
pub const FORMULA_COLUMN: u32 = 6;

/// A workbook with the data and `formulas` in column F, recalculated.
pub fn evaluate(formulas: &[&str]) -> Engine {
    let mut e = Engine::new_empty().expect("empty workbook");
    for (row, col, value) in data() {
        let input = match value {
            Data::Number(n) => n.to_string(),
            Data::Text(t) => t.to_string(),
        };
        e.set_input(CellAddr::new(0, row, col), &input).expect("data");
    }
    for (i, f) in formulas.iter().enumerate() {
        e.set_input(CellAddr::new(0, i as u32 + 1, FORMULA_COLUMN), f)
            .expect("formula");
    }
    e.recalculate();
    e
}

/// Whether `value` is the result written as `excel` (numbers to 9 significant digits).
pub fn matches(excel: &str, value: &CellValue) -> bool {
    match value {
        CellValue::Text(s) => {
            excel.len() >= 2
                && excel.starts_with('"')
                && excel.ends_with('"')
                && excel[1..excel.len() - 1] == *s
        }
        CellValue::Bool(b) => excel == if *b { "TRUE" } else { "FALSE" },
        CellValue::Error(e) => excel == e.code(),
        CellValue::Number(n) => excel
            .parse::<f64>()
            .is_ok_and(|x| (x - n).abs() <= 1e-9 * x.abs().max(1.0)),
        CellValue::Empty => excel.is_empty(),
    }
}

/// A value written the way `Case::excel` is.
pub fn shown(value: &CellValue) -> String {
    match value {
        CellValue::Text(s) => format!("\"{s}\""),
        CellValue::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        CellValue::Error(e) => e.code().to_string(),
        CellValue::Number(n) => number(*n),
        CellValue::Empty => String::new(),
    }
}

/// A number to 12 significant digits, without trailing zeros.
pub fn number(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    let s = format!("{:.11e}", n);
    let v: f64 = s.parse().unwrap_or(n);
    let plain = format!("{v}");
    if plain.len() <= 20 {
        plain
    } else {
        format!("{v:e}")
    }
}

/// Names of the functions a formula calls (upper case, with dots: `CEILING.MATH`).
pub fn function_names(formula: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_text = false;
    let mut word = String::new();
    for ch in formula.chars() {
        if ch == '"' {
            in_text = !in_text;
            word.clear();
            continue;
        }
        if in_text {
            continue;
        }
        if ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' {
            word.push(ch);
        } else {
            if ch == '(' && word.starts_with(|c: char| c.is_ascii_alphabetic()) {
                names.push(word.to_ascii_uppercase());
            }
            word.clear();
        }
    }
    names
}

#[cfg(test)]
mod tests;
