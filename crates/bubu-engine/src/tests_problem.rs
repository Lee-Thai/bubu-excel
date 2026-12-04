use bubu_model::CellAddr;

use crate::{Engine, FormulaProblem};

fn engine() -> Engine {
    Engine::new_empty().unwrap()
}

#[test]
fn valid_input_and_auto_closed_parentheses_are_accepted() {
    let mut e = engine();
    let a = CellAddr::new(0, 1, 1);
    assert_eq!(e.check_input(a, "123"), None);
    assert_eq!(e.check_input(a, "Hóa đơn"), None);
    assert_eq!(e.check_input(a, "=SUM(B1:B3)"), None);
    assert_eq!(e.check_input(a, "=SUM(B1:B3"), None);
    assert_eq!(e.check_input(a, "=Sheet1!B1*2"), None);
    // Unknown functions give #NAME? like Excel, they are not a syntax error.
    assert_eq!(e.check_input(a, "=FOO(1)"), None);
}

#[test]
fn syntax_errors_are_reported_and_change_nothing() {
    let mut e = engine();
    let a = CellAddr::new(0, 1, 1);
    assert_eq!(e.check_input(a, "=1+"), Some(FormulaProblem::Syntax));
    assert_eq!(e.check_input(a, "=1*/2"), Some(FormulaProblem::Syntax));
    assert_eq!(e.formula(a).unwrap(), None);
    assert!(!e.can_undo());
}

#[test]
fn references_to_missing_sheets_are_reported() {
    let mut e = engine();
    let a = CellAddr::new(0, 1, 1);
    assert_eq!(
        e.check_input(a, "=VLOOKUP(C7,'T11'!B6:G60,4,0)"),
        Some(FormulaProblem::MissingSheet("T11".into()))
    );
    assert_eq!(
        e.check_input(a, "=1+'Sổ cái'!A1"),
        Some(FormulaProblem::MissingSheet("Sổ cái".into()))
    );
    assert_eq!(e.check_input(a, "=sheet1!A1"), None);
}

#[test]
fn circular_references_are_detected_after_recalculation() {
    let mut e = engine();
    let a = CellAddr::new(0, 3, 1);
    e.set_input(a, "=SUM(A1:A5)").unwrap();
    e.recalculate_changed();
    assert!(e.is_circular(a));
    e.set_input(a, "=SUM(A1:A2)").unwrap();
    e.recalculate_changed();
    assert!(!e.is_circular(a));
}
