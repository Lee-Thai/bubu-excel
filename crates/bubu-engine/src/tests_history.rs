//! Undo/redo: every edit is one step, values after undo match a full recalculation.

use bubu_model::{CellAddr, CellRange, CellValue, StylePatch};

use crate::Engine;

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn num(e: &Engine, row: u32, col: u32) -> CellValue {
    e.value(a(row, col)).unwrap()
}

/// Values of A1:C30 after an incremental recalculation, checked against a full one.
fn snapshot(e: &mut Engine) -> Vec<CellValue> {
    e.recalculate_changed();
    let cells: Vec<CellValue> = (1..=30)
        .flat_map(|r| (1..=3).map(move |c| (r, c)))
        .map(|(r, c)| num(e, r, c))
        .collect();
    let mut full = Vec::new();
    // Same workbook recalculated from scratch must give the same values.
    e.recalculate();
    for r in 1..=30 {
        for c in 1..=3 {
            full.push(num(e, r, c));
        }
    }
    assert_eq!(cells, full, "incremental recalculation differs from a full one");
    cells
}

#[test]
fn undo_and_redo_fifty_steps() {
    let mut e = Engine::new_empty().unwrap();
    let mut states = vec![snapshot(&mut e)];
    for i in 1..=25u32 {
        e.set_input(a(i, 1), &(i * 10).to_string()).unwrap();
        states.push(snapshot(&mut e));
        let formula = if i == 1 {
            "=A1".to_string()
        } else {
            format!("=B{}+A{i}", i - 1)
        };
        e.set_input(a(i, 2), &formula).unwrap();
        states.push(snapshot(&mut e));
    }
    // A few edits of cells that formulas depend on.
    e.set_input(a(3, 1), "1000").unwrap();
    states.push(snapshot(&mut e));
    e.clear_range(&CellRange::new(0, 5, 1, 8, 1)).unwrap();
    states.push(snapshot(&mut e));
    assert_eq!(states.len(), 53);

    for i in (0..52).rev() {
        assert!(e.undo().unwrap());
        assert_eq!(snapshot(&mut e), states[i], "after undo back to state {i}");
    }
    assert!(!e.can_undo());
    for (i, expected) in states.iter().enumerate().skip(1) {
        assert!(e.redo().unwrap());
        assert_eq!(&snapshot(&mut e), expected, "after redo to state {i}");
    }
    assert!(!e.can_redo());
}

#[test]
fn a_new_edit_drops_the_redo_steps() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "1").unwrap();
    e.set_input(a(1, 1), "2").unwrap();
    e.undo().unwrap();
    assert!(e.can_redo());
    e.set_input(a(1, 1), "3").unwrap();
    assert!(!e.can_redo());
}

#[test]
fn style_merge_and_clear_are_single_steps() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "x").unwrap();
    e.set_input(a(1, 2), "y").unwrap();
    let bold = StylePatch {
        bold: Some(true),
        ..Default::default()
    };
    e.apply_style(&[CellRange::new(0, 1, 1, 3, 3)], &bold).unwrap();
    e.merge_cells(&CellRange::new(0, 1, 1, 1, 3), true).unwrap();
    assert_eq!(num(&e, 1, 2), CellValue::Empty);

    e.undo().unwrap(); // the merge, its clearing and centering together
    assert!(e.sheet_layout(0).unwrap().merged.is_empty());
    assert_eq!(num(&e, 1, 2), CellValue::Text("y".into()));
    assert!(e.cell_style(a(1, 1)).unwrap().bold);
    e.undo().unwrap(); // bold on all 9 cells
    assert!(!e.cell_style(a(1, 1)).unwrap().bold);
    assert!(!e.cell_style(a(3, 3)).unwrap().bold);

    e.clear_range(&CellRange::new(0, 1, 1, 1, 2)).unwrap();
    e.undo().unwrap();
    assert_eq!(num(&e, 1, 1), CellValue::Text("x".into()));
    assert_eq!(num(&e, 1, 2), CellValue::Text("y".into()));
}

#[test]
fn grouped_edits_undo_together() {
    let mut e = Engine::new_empty().unwrap();
    e.grouped(|e| {
        e.set_input(a(1, 1), "1")?;
        e.set_input(a(2, 1), "2")?;
        e.set_input(a(3, 1), "=A1+A2")
    })
    .unwrap();
    e.recalculate_changed();
    assert_eq!(num(&e, 3, 1), CellValue::Number(3.0));
    e.undo().unwrap();
    assert!(!e.can_undo());
    assert_eq!(num(&e, 1, 1), CellValue::Empty);
}

#[test]
fn fitted_row_heights_are_not_undo_steps() {
    let mut e = Engine::new_empty().unwrap();
    e.set_row_height(0, 2, 30.0, false).unwrap();
    assert!(!e.can_undo());
    e.set_row_height(0, 3, 40.0, true).unwrap();
    assert!(e.can_undo());
    e.undo().unwrap();
    let rows = e.sheet_layout(0).unwrap().rows;
    assert!(rows.iter().all(|r| r.first != 3 || (r.size - 40.0).abs() > 0.01));
    assert!(rows
        .iter()
        .any(|r| r.first == 2 && (r.size - 30.0).abs() < 0.01 && !r.custom));
}

#[test]
fn history_keeps_the_last_two_hundred_steps() {
    let mut e = Engine::new_empty().unwrap();
    for i in 1..=250u32 {
        e.set_input(a(1, 1), &i.to_string()).unwrap();
    }
    let mut undone = 0;
    while e.undo().unwrap() {
        undone += 1;
    }
    assert_eq!(undone, crate::history::MAX_UNDO_STEPS);
    assert_eq!(num(&e, 1, 1), CellValue::Number(50.0));
}
