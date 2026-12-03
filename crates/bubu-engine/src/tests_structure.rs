//! Inserting, deleting and hiding rows/columns, frozen panes.

use bubu_model::{CellAddr, CellValue};

use crate::{Axis, Engine};

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn ledger() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    for (i, v) in ["100", "200", "300"].iter().enumerate() {
        e.set_input(a(i as u32 + 1, 1), v).unwrap();
    }
    e.set_input(a(4, 1), "=SUM(A1:A3)").unwrap();
    e.set_input(a(1, 3), "=A2*2").unwrap();
    e.recalculate();
    e
}

#[test]
fn inserting_rows_moves_cells_and_formulas_follow() {
    let mut e = ledger();
    e.insert(0, Axis::Rows, 2, 2).unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(a(4, 1)).unwrap(), CellValue::Number(200.0));
    assert_eq!(e.formula(a(6, 1)).unwrap().as_deref(), Some("=SUM(A1:A5)"));
    assert_eq!(e.formula(a(1, 3)).unwrap().as_deref(), Some("=A4*2"));
    // A new value inside the summed range counts.
    e.set_input(a(2, 1), "5").unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(a(6, 1)).unwrap(), CellValue::Number(605.0));
    e.undo().unwrap();
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(e.formula(a(4, 1)).unwrap().as_deref(), Some("=SUM(A1:A3)"));
    assert_eq!(e.value(a(4, 1)).unwrap(), CellValue::Number(600.0));
}

#[test]
fn deleting_a_referenced_row_gives_ref_errors_and_undo_restores() {
    let mut e = ledger();
    e.delete(0, Axis::Rows, 2, 1).unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(a(3, 1)).unwrap(), CellValue::Number(400.0));
    assert!(matches!(e.value(a(1, 3)).unwrap(), CellValue::Error(_)));
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(a(2, 1)).unwrap(), CellValue::Number(200.0));
    assert_eq!(e.value(a(1, 3)).unwrap(), CellValue::Number(400.0));
    assert_eq!(e.formula(a(4, 1)).unwrap().as_deref(), Some("=SUM(A1:A3)"));
    e.redo().unwrap();
    e.recalculate_changed();
    assert!(matches!(e.value(a(1, 3)).unwrap(), CellValue::Error(_)));
    assert_eq!(e.value(a(3, 1)).unwrap(), CellValue::Number(400.0));
}

#[test]
fn references_from_other_sheets_survive_delete_and_undo() {
    let mut e = ledger();
    e.model_mut().add_sheet("Sổ 2").unwrap();
    let other = CellAddr::new(1, 1, 1);
    e.set_input(other, "='Sheet1'!A2+1").unwrap();
    e.recalculate();
    e.delete(0, Axis::Rows, 2, 1).unwrap();
    e.recalculate_changed();
    assert!(matches!(e.value(other).unwrap(), CellValue::Error(_)));
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(other).unwrap(), CellValue::Number(201.0));
}

#[test]
fn inserting_and_deleting_columns() {
    let mut e = ledger();
    e.insert(0, Axis::Columns, 1, 1).unwrap();
    e.recalculate_changed();
    assert_eq!(e.formula(a(1, 4)).unwrap().as_deref(), Some("=B2*2"));
    e.delete(0, Axis::Columns, 1, 1).unwrap();
    e.recalculate_changed();
    assert_eq!(e.formula(a(1, 3)).unwrap().as_deref(), Some("=A2*2"));
    assert_eq!(e.value(a(1, 3)).unwrap(), CellValue::Number(400.0));
}

#[test]
fn hiding_rows_and_columns_is_undoable() {
    let mut e = ledger();
    e.set_hidden(0, Axis::Rows, 2, 3, true).unwrap();
    e.set_hidden(0, Axis::Columns, 2, 2, true).unwrap();
    let l = e.sheet_layout(0).unwrap();
    assert!(l.rows.iter().any(|r| r.first == 2 && r.hidden));
    assert!(l.rows.iter().any(|r| r.first == 3 && r.hidden));
    assert!(l.columns.iter().any(|c| c.first <= 2 && c.last >= 2 && c.hidden));
    e.undo().unwrap();
    e.undo().unwrap();
    let l = e.sheet_layout(0).unwrap();
    assert!(!l.rows.iter().any(|r| r.hidden));
    assert!(!l.columns.iter().any(|c| c.hidden));
}

#[test]
fn freezing_panes_is_one_undo_step() {
    let mut e = ledger();
    e.set_frozen(0, 1, 2).unwrap();
    assert_eq!(e.frozen(0).unwrap(), (1, 2));
    e.undo().unwrap();
    assert_eq!(e.frozen(0).unwrap(), (0, 0));
}
