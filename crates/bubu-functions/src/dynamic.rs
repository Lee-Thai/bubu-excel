//! Dynamic array functions (Excel 365): FILTER, SORT, SORTBY, UNIQUE,
//! SEQUENCE, TRANSPOSE, LET, LAMBDA.
//!
//! `CASES` wrap the array into one value (INDEX, ROWS, SUM...) so they fit the
//! one-formula-per-row table. `SPILLS` check whole spilled ranges: each formula
//! gets its own anchor (`spill_anchor`), far from the others, and every cell
//! of the result is compared, plus the cells just past it, which must stay empty.

use bubu_engine::Engine;
use bubu_model::CellAddr;

use crate::{c, data, lo_differs, Case, Data};

pub const CASES: &[Case] = &[
    c("=INDEX(SORT(A1:A10),1)", "1"),
    c("=INDEX(SORT(A1:A10,1,-1),2)", "9"),
    c("=SUM(SORT(B1:B10))", "33.25"),
    c("=SUM(FILTER(A1:A10,A1:A10>5))", "40"),
    c("=ROWS(FILTER(A1:A10,B1:B10<0))", "2"),
    c("=COUNTA(FILTER(C1:C10,C1:C10=\"cam\"))", "3"),
    c("=FILTER(A1:A10,A1:A10>100,\"không có\")", "\"không có\""),
    c("=ROWS(UNIQUE(C1:C10))", "4"),
    c("=INDEX(UNIQUE(C1:C10),3)", "\"chuối\""),
    c("=SUM(SEQUENCE(4))", "10"),
    c("=INDEX(SEQUENCE(3,3,10,5),2,3)", "35"),
    c("=INDEX(SORTBY(C1:C10,A1:A10,-1),1)", "\"táo\""),
    c("=LET(x,5,y,x*2,x+y)", "15"),
    c("=LET(r,SORT(A1:A10),INDEX(r,10))", "10"),
    // LibreOffice has no LAMBDA: #NAME?
    lo_differs("=LAMBDA(x,x*2)(21)", "42"),
];

/// A formula whose result spills, and Excel's result row by row.
#[derive(Debug, Clone, Copy)]
pub struct Spill {
    pub formula: &'static str,
    pub excel: &'static [&'static [&'static str]],
}

const fn s(formula: &'static str, excel: &'static [&'static [&'static str]]) -> Spill {
    Spill { formula, excel }
}

pub const SPILLS: &[Spill] = &[
    s(
        "=SORT(A1:A10)",
        &[
            &["1"],
            &["2"],
            &["3"],
            &["4"],
            &["5"],
            &["6"],
            &["7"],
            &["8"],
            &["9"],
            &["10"],
        ],
    ),
    s(
        "=SORT(A1:A10,1,-1)",
        &[
            &["10"],
            &["9"],
            &["8"],
            &["7"],
            &["6"],
            &["5"],
            &["4"],
            &["3"],
            &["2"],
            &["1"],
        ],
    ),
    s("=FILTER(A1:A10,A1:A10>6)", &[&["7"], &["9"], &["8"], &["10"]]),
    s("=FILTER(C1:C10,A1:A10>8)", &[&["\"chuối\""], &["\"táo\""]]),
    s(
        "=UNIQUE(C1:C10)",
        &[&["\"táo\""], &["\"cam\""], &["\"chuối\""], &["\"nho\""]],
    ),
    s("=SEQUENCE(2,3)", &[&["1", "2", "3"], &["4", "5", "6"]]),
    s(
        "=SORTBY(C1:C3,A1:A3,1)",
        &[&["\"táo\""], &["\"táo\""], &["\"cam\""]],
    ),
    s("=TRANSPOSE(A1:A3)", &[&["3", "7", "2"]]),
    s("=LET(x,A1:A3,x*2)", &[&["6"], &["14"], &["4"]]),
    s(
        "=SORT(H2:J7,3,-1)",
        &[
            &["\"nho\"", "\"Bắc\"", "40"],
            &["\"cam\"", "\"Bắc\"", "30"],
            &["\"cam\"", "\"Nam\"", "25"],
            &["\"táo\"", "\"Nam\"", "15"],
            &["\"táo\"", "\"Bắc\"", "10"],
            &["\"táo\"", "\"Bắc\"", "5"],
        ],
    ),
    s("=UNIQUE(H2:H7)", &[&["\"táo\""], &["\"cam\""], &["\"nho\""]]),
    s(
        "=FILTER(H2:J7,I2:I7=\"Nam\")",
        &[&["\"cam\"", "\"Nam\"", "25"], &["\"táo\"", "\"Nam\"", "15"]],
    ),
];

/// First column of the spill area (N): right of the data and of column F.
pub const SPILL_COLUMN: u32 = 14;
/// Rows between two anchors: more than the tallest result, so none overlap.
const SPILL_STEP: u32 = 12;

/// Where spill `i` is written (row, column), from 1.
pub fn spill_anchor(i: usize) -> (u32, u32) {
    (1 + SPILL_STEP * i as u32, SPILL_COLUMN)
}

/// A workbook with the data and every spill at its anchor, recalculated.
pub fn evaluate_spills() -> Engine {
    let mut e = Engine::new_empty().expect("empty workbook");
    for (row, col, value) in data() {
        let input = match value {
            Data::Number(n) => n.to_string(),
            Data::Text(t) => t.to_string(),
        };
        e.set_input(CellAddr::new(0, row, col), &input).expect("data");
    }
    for (i, spill) in SPILLS.iter().enumerate() {
        let (row, col) = spill_anchor(i);
        e.set_input(CellAddr::new(0, row, col), spill.formula)
            .expect("formula");
    }
    e.recalculate();
    e
}

/// Every cell a spill should fill, and the cells just past it that must stay
/// empty: (row, column, Excel's value; "" for empty).
pub fn spill_cells(i: usize) -> Vec<(u32, u32, &'static str)> {
    let (row, col) = spill_anchor(i);
    let rows = SPILLS[i].excel;
    let width = rows.iter().map(|r| r.len()).max().unwrap_or(0) as u32;
    let mut out = Vec::new();
    for (r, values) in rows.iter().enumerate() {
        for (c, v) in values.iter().enumerate() {
            out.push((row + r as u32, col + c as u32, *v));
        }
        out.push((row + r as u32, col + width, ""));
    }
    for c in 0..width {
        out.push((row + rows.len() as u32, col + c, ""));
    }
    out
}
