//! Worksheet operations and the warning about formulas that use a sheet.

use bubu_model::{CellAddr, CellValue};

use crate::Engine;

fn book() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    e.rename_sheet(0, "Thu").unwrap();
    e.add_sheet(0).unwrap();
    e.rename_sheet(1, "Chi tiêu").unwrap();
    e.set_input(CellAddr::new(1, 1, 1), "250").unwrap();
    e.set_input(CellAddr::new(0, 1, 1), "='Chi tiêu'!A1*2").unwrap();
    e.recalculate();
    e
}

fn names(e: &Engine) -> Vec<String> {
    e.sheets().into_iter().map(|s| s.name).collect()
}

#[test]
fn add_rename_move_and_undo() {
    let mut e = book();
    assert_eq!(names(&e), ["Thu", "Chi tiêu"]);
    let i = e.add_sheet(0).unwrap();
    assert_eq!(i, 1);
    assert_eq!(names(&e).len(), 3);
    e.move_sheet(1, 2).unwrap();
    assert_eq!(names(&e)[1], "Chi tiêu");
    e.undo().unwrap();
    e.undo().unwrap();
    assert_eq!(names(&e), ["Thu", "Chi tiêu"]);
}

#[test]
fn renaming_updates_formulas() {
    let mut e = book();
    e.rename_sheet(1, "Chi").unwrap();
    e.recalculate_changed();
    assert_eq!(
        e.formula(CellAddr::new(0, 1, 1)).unwrap().as_deref(),
        Some("=Chi!A1*2")
    );
    assert_eq!(e.value(CellAddr::new(0, 1, 1)).unwrap(), CellValue::Number(500.0));
}

#[test]
fn counts_formulas_that_use_a_sheet() {
    let e = book();
    assert_eq!(e.sheet_references(1).unwrap(), 1);
    assert_eq!(e.sheet_references(0).unwrap(), 0);
}

#[test]
fn deleting_a_used_sheet_and_undo_restores_formulas() {
    let mut e = book();
    e.delete_sheet(1).unwrap();
    e.recalculate_changed();
    assert!(matches!(
        e.value(CellAddr::new(0, 1, 1)).unwrap(),
        CellValue::Error(_)
    ));
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(names(&e), ["Thu", "Chi tiêu"]);
    assert_eq!(e.value(CellAddr::new(0, 1, 1)).unwrap(), CellValue::Number(500.0));
}

#[test]
fn the_last_visible_sheet_stays() {
    let mut e = book();
    e.set_sheet_hidden(1, true).unwrap();
    assert!(e.set_sheet_hidden(0, true).is_err());
    assert!(e.delete_sheet(0).is_err());
    e.set_sheet_hidden(1, false).unwrap();
    assert!(e.sheets().iter().all(|s| !s.hidden));
}

#[test]
fn tab_colour() {
    let mut e = book();
    e.set_sheet_color(1, Some("#FF0000")).unwrap();
    assert_eq!(e.sheets()[1].color.as_deref(), Some("#FF0000"));
    e.set_sheet_color(1, None).unwrap();
    assert_eq!(e.sheets()[1].color, None);
    e.undo().unwrap();
    assert_eq!(e.sheets()[1].color.as_deref(), Some("#FF0000"));
}
