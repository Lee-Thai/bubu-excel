//! Conditional formatting and lookups that miss their key.

use bubu_model::{CellAddr, CellRange, CellValue, CompareOp, CondHighlight, CondRule};

use crate::Engine;

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn red() -> CondHighlight {
    CondHighlight {
        fill: Some("#FFC7CE".into()),
        font_color: Some("#9C0006".into()),
        bold: false,
    }
}

fn fill(e: &Engine, row: u32, col: u32) -> Option<String> {
    e.cell_look(a(row, col)).unwrap().0.fill
}

fn book(values: &[&str]) -> Engine {
    let mut e = Engine::new_empty().unwrap();
    for (i, v) in values.iter().enumerate() {
        e.set_input(a(i as u32 + 1, 1), v).unwrap();
    }
    e.recalculate();
    e
}

#[test]
fn duplicates_are_highlighted_ignoring_case_and_blanks() {
    let mut e = book(&["KH01", "kh01", "KH02", "", "5", "5", "6"]);
    let column = CellRange::new(0, 1, 1, 1_048_576, 1);
    e.add_conditional_format(&[column], &CondRule::Duplicate, &red())
        .unwrap();
    e.recalculate_changed();
    let hit: Vec<u32> = (1..=8).filter(|&r| fill(&e, r, 1).is_some()).collect();
    assert_eq!(hit, vec![1, 2, 5, 6]);
    assert_eq!(e.cell_look(a(1, 1)).unwrap().0.color.as_deref(), Some("#9C0006"));

    // Editing a cell updates the highlight without a full recalculation.
    e.set_input(a(3, 1), "KH01").unwrap();
    e.set_input(a(6, 1), "7").unwrap();
    e.recalculate_changed();
    let hit: Vec<u32> = (1..=8).filter(|&r| fill(&e, r, 1).is_some()).collect();
    assert_eq!(hit, vec![1, 2, 3]);
}

#[test]
fn rules_are_listed_deleted_and_undone() {
    let mut e = book(&["1", "20", "300"]);
    let r = CellRange::new(0, 1, 1, 3, 1);
    let more = CondRule::Compare {
        op: CompareOp::Greater,
        value: "10".into(),
        value2: None,
    };
    e.add_conditional_format(&[r], &more, &red()).unwrap();
    e.recalculate_changed();
    assert_eq!(fill(&e, 1, 1), None);
    assert_eq!(fill(&e, 2, 1).as_deref(), Some("#FFC7CE"));

    let list = e.conditional_formats(0).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].range, "A1:A3");
    assert_eq!(list[0].rule, more);
    assert_eq!(list[0].highlight, Some(red()));

    e.delete_conditional_format(0, list[0].index).unwrap();
    e.recalculate_changed();
    assert!(e.conditional_formats(0).unwrap().is_empty());
    assert_eq!(fill(&e, 2, 1), None);

    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(e.conditional_formats(0).unwrap().len(), 1);
    assert_eq!(fill(&e, 3, 1).as_deref(), Some("#FFC7CE"));
}

#[test]
fn formula_rule_is_relative_to_the_top_left_cell() {
    let mut e = book(&["1", "-2", "3"]);
    for row in 1..=3 {
        e.set_input(a(row, 2), "x").unwrap();
    }
    e.recalculate();
    let rule = CondRule::Formula {
        formula: "=$A1<0".into(),
    };
    e.add_conditional_format(&[CellRange::new(0, 1, 2, 3, 2)], &rule, &red())
        .unwrap();
    e.recalculate_changed();
    let hit: Vec<u32> = (1..=3).filter(|&r| fill(&e, r, 2).is_some()).collect();
    assert_eq!(hit, vec![2]);
    assert_eq!(e.conditional_formats(0).unwrap()[0].rule, rule);
}

#[test]
fn data_bars_run_from_zero() {
    let mut e = book(&["0", "5", "10", "-10"]);
    let rule = CondRule::DataBar {
        color: "#638EC6".into(),
    };
    e.add_conditional_format(&[CellRange::new(0, 1, 1, 4, 1)], &rule, &CondHighlight::default())
        .unwrap();
    e.recalculate_changed();
    let bar = |r| e.cell_look(a(r, 1)).unwrap().1.unwrap();
    assert!((bar(3).value - 1.0).abs() < 1e-9);
    assert!((bar(4).value - 0.0).abs() < 1e-9);
    assert!((bar(2).axis - 0.5).abs() < 1e-9);
    assert!((bar(2).value - 0.75).abs() < 1e-9);
    assert_eq!(bar(2).color, "#638EC6");
    assert!(e.cell_look(a(5, 1)).unwrap().1.is_none());
}

#[test]
fn bad_rules_are_refused() {
    let mut e = book(&["1"]);
    let r = [CellRange::new(0, 1, 1, 1, 1)];
    let empty = CondRule::Compare {
        op: CompareOp::Between,
        value: "1".into(),
        value2: None,
    };
    assert!(e.add_conditional_format(&r, &empty, &red()).is_err());
    let bad = CondRule::Formula {
        formula: "=SUM(".into(),
    };
    assert!(e.add_conditional_format(&r, &bad, &red()).is_err());
    assert!(e.conditional_formats(0).unwrap().is_empty());
}

/// A list of codes in D, and lookups of the codes in A against it in B and C.
fn ledger() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    for (i, code) in ["KH1", "KH2", "KH3"].iter().enumerate() {
        e.set_input(a(i as u32 + 1, 4), code).unwrap();
        e.set_input(a(i as u32 + 1, 5), &format!("{}", (i + 1) * 100))
            .unwrap();
    }
    let keys = ["KH1", "KX9", "", "kh3", "KH7"];
    for (i, key) in keys.iter().enumerate() {
        let r = i as u32 + 1;
        e.set_input(a(r, 1), key).unwrap();
        e.set_input(a(r, 2), &format!("=IFNA(VLOOKUP(A{r},$D:$E,2,FALSE),\"\")"))
            .unwrap();
        e.set_input(a(r, 3), &format!("=IFERROR(MATCH(A{r},$D$1:$D$3,0),0)"))
            .unwrap();
    }
    e.recalculate();
    e
}

#[test]
fn lookups_that_miss_are_found_inside_ifna() {
    let e = ledger();
    // Row 3 looks up an empty key: a miss, as Excel shows #N/A for it.
    // "kh3" matches "KH3".
    assert_eq!(e.lookup_miss_rows(0), vec![2, 3, 5]);
    assert_eq!(e.lookup_miss_cells(0).len(), 6);
    assert_eq!(e.value(a(3, 2)).unwrap(), CellValue::Text(String::new()));
    assert!(e.lookup_miss_rows(1).is_empty());
}

#[test]
fn lookup_misses_follow_edits() {
    let mut e = ledger();
    // Fix one key, break another, and add the missing code to the list.
    e.set_input(a(2, 1), "KH2").unwrap();
    e.set_input(a(1, 1), "KH0").unwrap();
    e.recalculate_changed();
    assert_eq!(e.lookup_miss_rows(0), vec![1, 3, 5]);
    e.set_input(a(4, 4), "KH7").unwrap();
    e.recalculate_changed();
    // MATCH reads only D1:D3, so row 5 still misses there.
    assert_eq!(e.lookup_miss_rows(0), vec![1, 3, 5]);
    assert_eq!(e.lookup_miss_cells(0).len(), 5);
    // A formula replaced by a value no longer counts.
    e.set_input(a(5, 3), "0").unwrap();
    e.recalculate_changed();
    assert_eq!(e.lookup_miss_rows(0), vec![1, 3]);
    // A full recalculation agrees.
    e.recalculate();
    assert_eq!(e.lookup_miss_rows(0), vec![1, 3]);
}

#[test]
fn approximate_lookups_are_not_misses() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 4), "10").unwrap();
    e.set_input(a(1, 1), "=IFNA(VLOOKUP(5,$D$1:$D$1,1,TRUE),0)")
        .unwrap();
    e.set_input(a(2, 1), "=IFNA(XLOOKUP(5,$D$1:$D$1,$D$1:$D$1),0)")
        .unwrap();
    e.set_input(a(3, 1), "=IFNA(HLOOKUP(5,$D$1:$D$1,1,FALSE),0)")
        .unwrap();
    e.recalculate();
    assert_eq!(e.lookup_miss_rows(0), vec![2, 3]);
}
