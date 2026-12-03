//! Sorting and AutoFilter on a small ledger (fake data).

use std::collections::BTreeSet;

use bubu_model::{CellAddr, CellRange, CellValue};

use crate::{Axis, Engine, SortBy};

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn text(e: &Engine, row: u32, col: u32) -> String {
    e.display_text(a(row, col)).unwrap()
}

/// Header in row 1; columns: name, amount, double the amount (formula).
fn ledger() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    for (c, h) in ["Tên", "Số tiền", "Gấp đôi"].iter().enumerate() {
        e.set_input(a(1, c as u32 + 1), h).unwrap();
    }
    let rows = [
        ("Đức", "300"),
        ("An", "100"),
        ("Ân", "500"),
        ("Bình", "200"),
        ("ăn uống", "400"),
    ];
    for (i, (name, amount)) in rows.iter().enumerate() {
        let r = i as u32 + 2;
        e.set_input(a(r, 1), name).unwrap();
        e.set_input(a(r, 2), amount).unwrap();
        e.set_input(a(r, 3), &format!("=B{r}*2")).unwrap();
    }
    e.set_input(a(7, 2), "=SUM(B2:B6)").unwrap();
    e.recalculate();
    e
}

fn names(e: &Engine) -> Vec<String> {
    (2..=6).map(|r| text(e, r, 1)).collect()
}

fn hidden_rows(e: &Engine) -> Vec<u32> {
    (2..=6)
        .filter(|&r| e.model().is_row_hidden(0, r as i32).unwrap())
        .collect()
}

#[test]
fn sorts_in_vietnamese_order_and_formulas_follow_their_row() {
    let mut e = ledger();
    let data = CellRange::new(0, 2, 1, 6, 3);
    e.sort_range(
        &data,
        &[SortBy {
            col: 1,
            descending: false,
        }],
    )
    .unwrap();
    e.recalculate_changed();
    assert_eq!(names(&e), ["An", "ăn uống", "Ân", "Bình", "Đức"]);
    assert_eq!(e.formula(a(2, 3)).unwrap().as_deref(), Some("=B2*2"));
    assert_eq!(e.value(a(4, 3)).unwrap(), CellValue::Number(1000.0));
    assert_eq!(e.value(a(7, 2)).unwrap(), CellValue::Number(1500.0));

    e.sort_range(
        &data,
        &[SortBy {
            col: 2,
            descending: true,
        }],
    )
    .unwrap();
    e.recalculate_changed();
    assert_eq!(names(&e), ["Ân", "ăn uống", "Đức", "Bình", "An"]);

    // Each sort is one undo step.
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(names(&e), ["An", "ăn uống", "Ân", "Bình", "Đức"]);
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(names(&e), ["Đức", "An", "Ân", "Bình", "ăn uống"]);
    assert_eq!(e.value(a(2, 3)).unwrap(), CellValue::Number(600.0));
}

#[test]
fn blanks_go_last_and_numbers_before_text() {
    let mut e = Engine::new_empty().unwrap();
    for (r, v) in ["b", "", "10", "a", "2"].iter().enumerate() {
        if !v.is_empty() {
            e.set_input(a(r as u32 + 1, 1), v).unwrap();
        }
    }
    let col = CellRange::new(0, 1, 1, 5, 1);
    e.sort_range(
        &col,
        &[SortBy {
            col: 1,
            descending: true,
        }],
    )
    .unwrap();
    let got: Vec<String> = (1..=5).map(|r| text(&e, r, 1)).collect();
    assert_eq!(got, ["b", "a", "10", "2", ""]);
}

#[test]
fn current_region_and_header_guess() {
    let e = ledger();
    let region = e.current_region(a(3, 2)).unwrap();
    assert_eq!(region, CellRange::new(0, 1, 1, 7, 3));
    assert!(e.looks_like_header(&region).unwrap());
    assert!(!e.looks_like_header(&CellRange::new(0, 2, 1, 6, 3)).unwrap());
}

#[test]
fn filter_hides_rows_and_undo_restores_rows_and_settings() {
    let mut e = ledger();
    e.set_auto_filter(0, Some(CellRange::new(0, 1, 1, 6, 3))).unwrap();
    let values: Vec<String> = e
        .filter_values(0, 1)
        .unwrap()
        .into_iter()
        .map(|v| v.text)
        .collect();
    // The filter takes in the total row under it (filled, like Excel); its blank name is last.
    assert_eq!(values, ["An", "ăn uống", "Ân", "Bình", "Đức", ""]);

    e.filter_column(0, 1, BTreeSet::from(["An".to_string(), "Đức".to_string()]))
        .unwrap();
    assert_eq!(hidden_rows(&e), [2, 3]);
    e.filter_column(0, 2, BTreeSet::from(["500".to_string()]))
        .unwrap();
    assert_eq!(hidden_rows(&e), [2, 3, 4]);
    let shown: Vec<bool> = e
        .filter_values(0, 1)
        .unwrap()
        .into_iter()
        .map(|v| v.shown)
        .collect();
    assert_eq!(shown, [false, true, true, true, false, true]);

    e.undo().unwrap();
    assert_eq!(hidden_rows(&e), [2, 3]);
    assert!(!e.auto_filter(0).unwrap().hidden.contains_key(&2));
    e.redo().unwrap();
    assert_eq!(hidden_rows(&e), [2, 3, 4]);

    // Turning the filter off shows everything; undo brings it back.
    e.set_auto_filter(0, None).unwrap();
    assert!(hidden_rows(&e).is_empty());
    assert!(e.auto_filter(0).is_none());
    e.undo().unwrap();
    assert_eq!(hidden_rows(&e), [2, 3, 4]);
    assert_eq!(e.auto_filter(0).unwrap().hidden.len(), 2);
    for _ in 0..3 {
        e.undo().unwrap();
    }
    assert!(e.auto_filter(0).is_none());
    assert!(hidden_rows(&e).is_empty());
}

#[test]
fn filter_grows_with_new_rows_and_follows_inserted_rows() {
    let mut e = ledger();
    e.set_auto_filter(0, Some(CellRange::new(0, 1, 1, 6, 3))).unwrap();
    e.set_input(a(8, 1), "Đức").unwrap();
    e.filter_column(0, 1, BTreeSet::from(["Đức".to_string()]))
        .unwrap();
    assert!(e.model().is_row_hidden(0, 8).unwrap());
    assert_eq!(e.auto_filter(0).unwrap().range.last_row, 8);

    e.insert(0, Axis::Rows, 1, 2).unwrap();
    assert_eq!(e.auto_filter(0).unwrap().range, CellRange::new(0, 3, 1, 10, 3));
    e.undo().unwrap();
    assert_eq!(e.auto_filter(0).unwrap().range, CellRange::new(0, 1, 1, 8, 3));
    e.delete(0, Axis::Rows, 1, 1).unwrap();
    assert!(e.auto_filter(0).is_none());
}

#[test]
fn sorting_a_filtered_range_filters_the_moved_rows_again() {
    let mut e = ledger();
    // No total row right under the data (it would be sorted with it, as in Excel).
    e.clear_range(&CellRange::new(0, 7, 2, 7, 2)).unwrap();
    e.set_auto_filter(0, Some(CellRange::new(0, 1, 1, 6, 3))).unwrap();
    e.filter_column(0, 1, BTreeSet::from(["An".to_string()])).unwrap();
    assert_eq!(hidden_rows(&e), [3]);
    e.sort_selection(&CellRange::new(0, 2, 2, 2, 2), 2, true).unwrap();
    e.recalculate_changed();
    assert_eq!(names(&e), ["Ân", "ăn uống", "Đức", "Bình", "An"]);
    assert_eq!(hidden_rows(&e), [6]);
    e.undo().unwrap();
    e.recalculate_changed();
    assert_eq!(hidden_rows(&e), [3]);
    assert_eq!(names(&e)[1], "An");
}

#[test]
fn a_selected_column_sorts_its_whole_table() {
    // Title merged over the table, a blank row, then the ledger's header and rows.
    let mut e = ledger();
    e.insert(0, Axis::Rows, 1, 2).unwrap();
    e.set_input(a(1, 1), "Sổ chi tiêu").unwrap();
    e.merge_cells(&CellRange::new(0, 1, 1, 1, 3), true).unwrap();
    e.recalculate_changed();
    // Whole column B, then part of it: rows move together, header and title stay.
    e.sort_selection(&CellRange::new(0, 1, 2, 1_048_576, 2), 2, false)
        .unwrap();
    e.recalculate_changed();
    let got: Vec<String> = (4..=8).map(|r| text(&e, r, 1)).collect();
    assert_eq!(got, ["An", "Bình", "Đức", "ăn uống", "Ân"]);
    assert_eq!(text(&e, 3, 2), "Số tiền");
    assert_eq!(text(&e, 1, 1), "Sổ chi tiêu");
    assert_eq!(text(&e, 4, 3), "200");
    e.sort_selection(&CellRange::new(0, 5, 2, 6, 2), 2, true).unwrap();
    // The total row below the table is part of its region, as in Excel.
    let got: Vec<String> = (4..=9).map(|r| text(&e, r, 1)).collect();
    assert_eq!(got, ["", "Ân", "ăn uống", "Đức", "Bình", "An"]);
}

#[test]
fn sorting_from_the_filter_header_ignores_the_selection() {
    // Title above the table; the ▾ list sorts from the filter's header cell.
    let mut e = ledger();
    e.insert(0, Axis::Rows, 1, 2).unwrap();
    e.set_input(a(1, 1), "Sổ chi tiêu").unwrap();
    e.merge_cells(&CellRange::new(0, 1, 1, 1, 3), true).unwrap();
    e.set_auto_filter(0, Some(CellRange::new(0, 3, 1, 8, 3))).unwrap();
    e.recalculate_changed();
    e.sort_selection(&CellRange::new(0, 3, 2, 3, 2), 2, true).unwrap();
    // The filter grows over the total row just below it, as Excel's does.
    let got: Vec<String> = (4..=9).map(|r| text(&e, r, 1)).collect();
    assert_eq!(got, ["", "Ân", "ăn uống", "Đức", "Bình", "An"]);
    assert_eq!(text(&e, 1, 1), "Sổ chi tiêu");
}
