//! Dynamic arrays: typing into a spill range blocks it (#SPILL!) like Excel 365,
//! clearing the blocker spills again, and cells reading the range follow.

use bubu_model::{CellAddr, CellValue, ErrorKind};

use crate::Engine;

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

/// Edits, recalculates the changed cells, and checks a full pass agrees.
fn edit(e: &mut Engine, addr: CellAddr, input: &str) {
    e.set_input(addr, input).unwrap();
    e.recalculate_changed();
    let cells = e.cells();
    let partial: Vec<CellValue> = cells.iter().map(|&c| e.value(c).unwrap()).collect();
    e.recalculate();
    for (c, before) in cells.iter().zip(partial) {
        assert_eq!(before, e.value(*c).unwrap(), "ô {}", c.a1());
    }
}

fn column(e: &Engine, col: u32, rows: u32) -> Vec<CellValue> {
    (1..=rows).map(|r| e.value(a(r, col)).unwrap()).collect()
}

#[test]
fn typing_into_a_spill_blocks_it_and_clearing_spills_again() {
    let mut e = Engine::new_empty().unwrap();
    edit(&mut e, a(1, 3), "=SUM(A1:A3)");
    edit(&mut e, a(1, 1), "=SEQUENCE(3)");
    let n = CellValue::Number;
    assert_eq!(column(&e, 1, 4), vec![n(1.0), n(2.0), n(3.0), CellValue::Empty]);
    assert_eq!(e.value(a(1, 3)).unwrap(), n(6.0));
    // A spilled cell has no formula or input of its own; the formula bar
    // shows the anchor's formula.
    assert_eq!(e.formula(a(2, 1)).unwrap(), None);
    assert_eq!(e.input_text(a(2, 1)).unwrap(), "");
    assert_eq!(e.spill_formula(a(2, 1)).as_deref(), Some("=SEQUENCE(3)"));
    assert_eq!(e.spill_formula(a(1, 1)), None);

    edit(&mut e, a(2, 1), "7");
    assert_eq!(
        column(&e, 1, 3),
        vec![CellValue::Error(ErrorKind::Spill), n(7.0), CellValue::Empty]
    );
    assert_eq!(e.value(a(1, 3)).unwrap(), CellValue::Error(ErrorKind::Spill));

    edit(&mut e, a(2, 1), "");
    assert_eq!(column(&e, 1, 3), vec![n(1.0), n(2.0), n(3.0)]);
    assert_eq!(e.value(a(1, 3)).unwrap(), n(6.0));
}

#[test]
fn a_spill_grows_and_shrinks_with_its_source() {
    let mut e = Engine::new_empty().unwrap();
    for (r, v) in [(1, "5"), (2, "1"), (3, "9")] {
        edit(&mut e, a(r, 1), v);
    }
    edit(&mut e, a(1, 2), "=FILTER(A1:A5,A1:A5>2)");
    let n = CellValue::Number;
    assert_eq!(column(&e, 2, 3), vec![n(5.0), n(9.0), CellValue::Empty]);
    edit(&mut e, a(4, 1), "4");
    assert_eq!(column(&e, 2, 4), vec![n(5.0), n(9.0), n(4.0), CellValue::Empty]);
    edit(&mut e, a(1, 1), "0");
    assert_eq!(column(&e, 2, 3), vec![n(9.0), n(4.0), CellValue::Empty]);
}

#[test]
fn a_spill_blocked_by_a_value_below_it() {
    let mut e = Engine::new_empty().unwrap();
    edit(&mut e, a(3, 1), "x");
    edit(&mut e, a(1, 1), "=SEQUENCE(3)");
    assert_eq!(e.value(a(1, 1)).unwrap(), CellValue::Error(ErrorKind::Spill));
    assert_eq!(e.value(a(2, 1)).unwrap(), CellValue::Empty);
    edit(&mut e, a(3, 1), "");
    assert_eq!(e.value(a(3, 1)).unwrap(), CellValue::Number(3.0));
}

#[test]
fn part_of_a_legacy_array_cannot_be_changed() {
    use crate::problem::FormulaProblem;
    let mut e = Engine::new_empty().unwrap();
    e.user
        .set_user_array_formula(0, 1, 1, 1, 2, "=SEQUENCE(2)")
        .unwrap();
    e.user
        .set_user_array_formula(0, 1, 3, 1, 1, "=SUM(A1:A2)")
        .unwrap();
    e.recalculate();
    assert_eq!(e.value(a(2, 1)).unwrap(), CellValue::Number(2.0));
    for addr in [a(1, 1), a(2, 1)] {
        assert_eq!(e.check_input(addr, "5"), Some(FormulaProblem::PartOfArray));
        assert_eq!(e.check_input(addr, ""), Some(FormulaProblem::PartOfArray));
    }
    // A one-cell array may be retyped; dynamic spills too.
    assert_eq!(e.check_input(a(1, 3), "=1"), None);
    assert_eq!(e.spill_formula(a(2, 1)), None);
    edit(&mut e, a(1, 5), "=SEQUENCE(2)");
    assert_eq!(e.check_input(a(2, 5), "5"), None);
}
