//! Data validation: lists, bounds, custom formulas, and keeping the rules
//! through edits, inserted rows and undo.

use bubu_model::{CellAddr, CellRange, CompareOp, ErrorStyle, Validation, ValidationKind};

use crate::{Axis, Engine};

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn rule(kind: ValidationKind, op: CompareOp, v1: &str, v2: &str) -> Validation {
    Validation {
        kind,
        op,
        value1: v1.into(),
        value2: v2.into(),
        error_title: "Sai".into(),
        error: "Không hợp lệ".into(),
        ..Default::default()
    }
}

fn set(e: &mut Engine, r: (u32, u32, u32, u32), v: &Validation) {
    e.set_validation(&[CellRange::new(0, r.0, r.1, r.2, r.3)], Some(v))
        .unwrap();
}

fn ok(e: &mut Engine, addr: CellAddr, input: &str) -> bool {
    e.check_validation(addr, input).is_none()
}

#[test]
fn literal_lists_compare_numbers_by_value_and_text_ignoring_case() {
    let mut e = Engine::new_empty().unwrap();
    set(
        &mut e,
        (1, 1, 10, 1),
        &rule(ValidationKind::List, CompareOp::Between, "Có, Không,1", ""),
    );
    assert!(ok(&mut e, a(2, 1), "có"));
    assert!(ok(&mut e, a(2, 1), "Không"));
    assert!(ok(&mut e, a(2, 1), "1.0"));
    assert!(!ok(&mut e, a(2, 1), "Khong"));
    assert!(ok(&mut e, a(2, 1), ""));
    // Outside the range nothing is checked; formulas are not checked.
    assert!(ok(&mut e, a(11, 1), "x"));
    assert!(ok(&mut e, a(2, 1), "=\"x\""));
    let bad = e.check_validation(a(2, 1), "x").unwrap();
    assert_eq!(
        (bad.style, bad.title.as_str(), bad.message.as_str()),
        (ErrorStyle::Stop, "Sai", "Không hợp lệ")
    );
    let items: Vec<String> = e
        .validation_list(a(3, 1))
        .unwrap()
        .into_iter()
        .map(|i| i.text)
        .collect();
    assert_eq!(items, vec!["Có", "Không", "1"]);
}

#[test]
fn lists_from_a_range_offer_its_values() {
    let mut e = Engine::new_empty().unwrap();
    for (i, v) in ["KH01", "001", "", "1500", "KH01"].iter().enumerate() {
        e.set_input(a(i as u32 + 1, 5), v).unwrap();
    }
    e.set_input(a(2, 5), "'001").unwrap();
    e.recalculate();
    set(
        &mut e,
        (1, 1, 5, 1),
        &rule(ValidationKind::List, CompareOp::Between, "=$E:$E", ""),
    );
    let items = e.validation_list(a(1, 1)).unwrap();
    let texts: Vec<&str> = items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(texts, vec!["KH01", "001", "1500"]);
    // Entering "001" from the list keeps it as text.
    assert_eq!(items[1].input, "'001");
    assert!(ok(&mut e, a(1, 1), "kh01"));
    assert!(ok(&mut e, a(1, 1), "'001"));
    assert!(!ok(&mut e, a(1, 1), "001"));
    assert!(ok(&mut e, a(1, 1), "1500"));
    assert!(!ok(&mut e, a(1, 1), "KH02"));
    // The list follows the cells it reads.
    e.set_input(a(6, 5), "KH02").unwrap();
    e.recalculate_changed();
    assert!(ok(&mut e, a(1, 1), "KH02"));
}

#[test]
fn numbers_dates_and_lengths_are_bounded() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 9), "50").unwrap();
    e.recalculate();
    set(
        &mut e,
        (1, 1, 9, 1),
        &rule(ValidationKind::Whole, CompareOp::Between, "1", "=$I$1"),
    );
    assert!(ok(&mut e, a(1, 1), "50"));
    assert!(!ok(&mut e, a(1, 1), "51"));
    assert!(!ok(&mut e, a(1, 1), "2.5"));
    assert!(!ok(&mut e, a(1, 1), "abc"));
    set(
        &mut e,
        (1, 2, 9, 2),
        &rule(ValidationKind::Decimal, CompareOp::Greater, "0", ""),
    );
    assert!(ok(&mut e, a(1, 2), "0.01"));
    assert!(!ok(&mut e, a(1, 2), "0"));
    set(
        &mut e,
        (1, 3, 9, 3),
        &rule(
            ValidationKind::Date,
            CompareOp::Between,
            "01/01/2024",
            "31/12/2024",
        ),
    );
    assert!(ok(&mut e, a(1, 3), "2024-06-15"));
    assert!(!ok(&mut e, a(1, 3), "2025-01-01"));
    set(
        &mut e,
        (1, 4, 9, 4),
        &rule(ValidationKind::TextLength, CompareOp::LessOrEqual, "5", ""),
    );
    assert!(ok(
        &mut e,
        a(1, 4),
        "Hà Nội"[..].chars().take(5).collect::<String>().as_str()
    ));
    assert!(!ok(&mut e, a(1, 4), "Hà Nội"));
}

#[test]
fn custom_rules_are_checked_once_written() {
    let mut e = Engine::new_empty().unwrap();
    let mut unique = rule(
        ValidationKind::Custom,
        CompareOp::Between,
        "=COUNTIF($A:$A,A1)=1",
        "",
    );
    unique.error_style = ErrorStyle::Warning;
    set(&mut e, (1, 1, 100, 1), &unique);
    e.set_input(a(1, 1), "KH01").unwrap();
    e.recalculate_changed();
    assert!(e.check_written(a(1, 1)).is_none());
    // Checked before writing: Custom rules are not.
    assert!(ok(&mut e, a(2, 1), "KH01"));
    e.set_input(a(2, 1), "KH01").unwrap();
    e.recalculate_changed();
    assert_eq!(e.check_written(a(2, 1)).unwrap().style, ErrorStyle::Warning);
    e.set_input(a(2, 1), "KH02").unwrap();
    e.recalculate_changed();
    assert!(e.check_written(a(2, 1)).is_none());
}

#[test]
fn a_new_rule_takes_its_cells_from_older_ones() {
    let mut e = Engine::new_empty().unwrap();
    let list = rule(ValidationKind::List, CompareOp::Between, "a,b", "");
    set(&mut e, (1, 1, 10, 3), &list);
    set(
        &mut e,
        (5, 2, 5, 2),
        &rule(ValidationKind::Whole, CompareOp::Greater, "0", ""),
    );
    let rules = e.validations(0);
    assert_eq!(rules.len(), 2);
    assert_eq!(e.validation_at(a(5, 2)).unwrap().kind, ValidationKind::Whole);
    assert_eq!(e.validation_at(a(5, 1)).unwrap().kind, ValidationKind::List);
    assert_eq!(e.validation_at(a(6, 2)).unwrap().kind, ValidationKind::List);
    // Clearing a block leaves the rest.
    e.set_validation(&[CellRange::new(0, 1, 1, 10, 1)], None).unwrap();
    assert!(e.validation_at(a(3, 1)).is_none());
    assert!(e.validation_at(a(3, 3)).is_some());
}

#[test]
fn rules_follow_rows_and_undo() {
    let mut e = Engine::new_empty().unwrap();
    set(
        &mut e,
        (2, 1, 10, 1),
        &rule(ValidationKind::List, CompareOp::Between, "a,b", ""),
    );
    e.insert(0, Axis::Rows, 1, 2).unwrap();
    e.recalculate_changed();
    assert_eq!(e.validations(0)[0].range, "A4:A12");
    e.delete(0, Axis::Rows, 5, 3).unwrap();
    e.recalculate_changed();
    assert_eq!(e.validations(0)[0].range, "A4:A9");
    e.undo().unwrap();
    assert_eq!(e.validations(0)[0].range, "A4:A12");
    e.undo().unwrap();
    assert_eq!(e.validations(0)[0].range, "A2:A10");
    e.undo().unwrap();
    assert!(e.validations(0).is_empty());
    e.redo().unwrap();
    assert_eq!(e.validations(0)[0].range, "A2:A10");
}

#[test]
fn rules_that_cannot_be_read_are_refused() {
    let mut e = Engine::new_empty().unwrap();
    let r = [CellRange::new(0, 1, 1, 1, 1)];
    assert!(e
        .set_validation(
            &r,
            Some(&rule(ValidationKind::Date, CompareOp::Greater, "2024", ""))
        )
        .is_err());
    assert!(e
        .set_validation(
            &r,
            Some(&rule(ValidationKind::List, CompareOp::Between, " , ", ""))
        )
        .is_err());
    assert!(e
        .set_validation(
            &r,
            Some(&rule(ValidationKind::Whole, CompareOp::Between, "1", ""))
        )
        .is_err());
    assert!(e.validations(0).is_empty());
    // Not showing errors: anything goes.
    let mut quiet = rule(ValidationKind::Whole, CompareOp::Greater, "0", "");
    quiet.show_error = false;
    e.set_validation(&r, Some(&quiet)).unwrap();
    assert!(ok(&mut e, a(1, 1), "-5"));
}
