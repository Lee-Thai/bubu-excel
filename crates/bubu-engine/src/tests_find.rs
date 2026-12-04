//! Find and Replace.

use bubu_model::{CellAddr, CellValue};

use crate::{Engine, FindOptions};

fn a(sheet: u32, row: u32, col: u32) -> CellAddr {
    CellAddr::new(sheet, row, col)
}

fn book() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    e.add_sheet(0).unwrap();
    let data = [
        (0, 1, 1, "Công ty Đức Thành"),
        (0, 2, 1, "CONG TY DUC"),
        (0, 3, 1, "KH001"),
        (0, 4, 1, "1500"),
        (0, 5, 1, "=A4*2"),
        (0, 6, 1, "=\"Đức\"&\" Anh\""),
        (1, 1, 2, "đức"),
    ];
    for (s, r, c, v) in data {
        e.set_input(a(s, r, c), v).unwrap();
    }
    e.recalculate();
    e
}

fn rows(found: &[CellAddr]) -> Vec<(u32, u32)> {
    found.iter().map(|c| (c.sheet, c.row)).collect()
}

#[test]
fn finds_with_and_without_marks_and_case() {
    let e = book();
    let loose = FindOptions {
        in_formulas: true,
        ..Default::default()
    };
    assert_eq!(
        rows(&e.find_cells(&[0, 1], "duc", &loose).unwrap()),
        vec![(0, 1), (0, 2), (0, 6), (1, 1)]
    );
    let marks = FindOptions {
        match_marks: true,
        ..loose
    };
    assert_eq!(
        rows(&e.find_cells(&[0, 1], "đức", &marks).unwrap()),
        vec![(0, 1), (0, 6), (1, 1)]
    );
    let exact = FindOptions {
        match_case: true,
        ..marks
    };
    assert_eq!(
        rows(&e.find_cells(&[0, 1], "Đức", &exact).unwrap()),
        vec![(0, 1), (0, 6)]
    );
    // Only the sheets asked for, in the order asked.
    assert_eq!(rows(&e.find_cells(&[1, 0], "đức", &marks).unwrap())[0], (1, 1));
    assert!(e.find_cells(&[0], "  ", &loose).unwrap().is_empty());
}

#[test]
fn finds_in_formulas_or_in_values() {
    let e = book();
    let formulas = FindOptions {
        in_formulas: true,
        ..Default::default()
    };
    let values = FindOptions::default();
    // "3000" is only the value of =A4*2; "A4" only its formula.
    assert!(e.find_cells(&[0], "3000", &formulas).unwrap().is_empty());
    assert_eq!(rows(&e.find_cells(&[0], "3000", &values).unwrap()), vec![(0, 5)]);
    assert_eq!(rows(&e.find_cells(&[0], "a4", &formulas).unwrap()), vec![(0, 5)]);
    // Whole cell.
    let whole = FindOptions {
        whole_cell: true,
        ..values
    };
    assert_eq!(
        rows(&e.find_cells(&[0], "duc anh", &whole).unwrap()),
        vec![(0, 6)]
    );
    assert!(e.find_cells(&[0], "duc", &whole).unwrap().is_empty());
}

#[test]
fn replaces_in_one_undo_step() {
    let mut e = book();
    let opts = FindOptions {
        in_formulas: true,
        ..Default::default()
    };
    let cells = e.find_cells(&[0], "kh", &opts).unwrap();
    let done = e.replace_in(&cells, "kh", "", &opts).unwrap();
    assert_eq!(done.cells, 1);
    // Text stays text.
    assert_eq!(e.value(a(0, 3, 1)).unwrap(), CellValue::Text("001".into()));

    let cells = e.find_cells(&[0], "duc", &opts).unwrap();
    let done = e.replace_in(&cells, "duc", "Minh", &opts).unwrap();
    assert_eq!(done.cells, 3);
    e.recalculate_changed();
    assert_eq!(
        e.value(a(0, 1, 1)).unwrap(),
        CellValue::Text("Công ty Minh Thành".into())
    );
    assert_eq!(e.value(a(0, 6, 1)).unwrap(), CellValue::Text("Minh Anh".into()));

    // A replacement that breaks a formula is skipped.
    // (IronCalc repairs most broken formulas; a dangling operator it cannot.)
    let cells = e.find_cells(&[0], "*2", &opts).unwrap();
    let done = e.replace_in(&cells, "*2", "+", &opts).unwrap();
    assert_eq!((done.cells, done.skipped), (0, 1));
    assert_eq!(e.formula(a(0, 5, 1)).unwrap().as_deref(), Some("=A4*2"));

    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(
        e.value(a(0, 1, 1)).unwrap(),
        CellValue::Text("Công ty Đức Thành".into())
    );
    assert_eq!(e.value(a(0, 6, 1)).unwrap(), CellValue::Text("Đức Anh".into()));
    assert_eq!(e.value(a(0, 3, 1)).unwrap(), CellValue::Text("001".into()));
}
