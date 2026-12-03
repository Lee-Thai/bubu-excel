//! Copy and paste: text for other programs, paste inside the app, Paste Special.

use bubu_model::{CellAddr, CellRange, CellValue, StylePatch};

use crate::{Engine, PasteMode};

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn r(r0: u32, c0: u32, r1: u32, c1: u32) -> CellRange {
    CellRange::new(0, r0, c0, r1, c1)
}

fn ledger() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "1234.5").unwrap();
    e.set_input(a(1, 2), "Tiền điện").unwrap();
    e.set_input(a(2, 1), "-20").unwrap();
    e.set_input(a(2, 2), "=A1*2").unwrap();
    e.apply_style(
        &[r(1, 1, 2, 1)],
        &StylePatch {
            num_fmt: Some("#,##0.00".into()),
            bold: Some(true),
            ..Default::default()
        },
    )
    .unwrap();
    e.recalculate();
    e
}

#[test]
fn copy_gives_tab_separated_text_and_exact_numbers_in_html() {
    let mut e = ledger();
    let c = e.copy(&r(1, 1, 2, 2), false).unwrap();
    assert_eq!(c.text, "1,234.50\tTiền điện\n-20.00\t2469");
    assert!(c.html.contains("sdval=\"1234.5\""));
    assert!(c.html.contains("sdval=\"-20\""));
    assert!(c.html.contains("<td sdnum=\"1033;0;@\">Tiền điện</td>"));
}

#[test]
fn text_with_tabs_or_newlines_is_quoted() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "dòng 1\ndòng \"2\"").unwrap();
    let c = e.copy(&r(1, 1, 1, 1), false).unwrap();
    assert_eq!(c.text, "\"dòng 1\ndòng \"\"2\"\"\"");
}

#[test]
fn pasting_our_copy_shifts_formulas_and_keeps_formatting() {
    let mut e = ledger();
    let c = e.copy(&r(1, 1, 2, 2), false).unwrap();
    let pasted = e.paste(&r(5, 1, 5, 1), &c.text, PasteMode::All).unwrap();
    assert_eq!(pasted, Some(r(5, 1, 6, 2)));
    e.recalculate_changed();
    assert_eq!(e.formula(a(6, 2)).unwrap().as_deref(), Some("=A5*2"));
    assert_eq!(e.value(a(6, 2)).unwrap(), CellValue::Number(2469.0));
    assert!(e.cell_style(a(5, 1)).unwrap().bold);
    assert_eq!(e.cell_style(a(5, 1)).unwrap().num_fmt, "#,##0.00");
    // The whole paste is one undo step.
    e.undo().unwrap();
    assert_eq!(e.value(a(5, 1)).unwrap(), CellValue::Empty);
    assert_eq!(e.value(a(6, 2)).unwrap(), CellValue::Empty);
}

#[test]
fn paste_special_values_formulas_and_formats() {
    let mut e = ledger();
    let c = e.copy(&r(1, 1, 2, 2), false).unwrap();

    e.paste(&r(10, 1, 10, 1), &c.text, PasteMode::Values).unwrap();
    assert_eq!(e.formula(a(11, 2)).unwrap(), None);
    assert_eq!(e.value(a(11, 2)).unwrap(), CellValue::Number(2469.0));
    assert_eq!(e.value(a(10, 1)).unwrap(), CellValue::Number(1234.5));
    assert!(!e.cell_style(a(10, 1)).unwrap().bold);

    e.paste(&r(20, 1, 20, 1), &c.text, PasteMode::Formulas).unwrap();
    assert_eq!(e.formula(a(21, 2)).unwrap().as_deref(), Some("=A20*2"));
    assert!(!e.cell_style(a(20, 1)).unwrap().bold);

    e.paste(&r(30, 1, 30, 1), &c.text, PasteMode::Formats).unwrap();
    assert_eq!(e.value(a(30, 1)).unwrap(), CellValue::Empty);
    assert!(e.cell_style(a(30, 1)).unwrap().bold);
}

#[test]
fn other_text_is_pasted_as_values() {
    let mut e = Engine::new_empty().unwrap();
    let pasted = e
        .paste(&r(2, 2, 2, 2), "1\tabc\r\n2.5\t=B2+1\r\n", PasteMode::All)
        .unwrap();
    assert_eq!(pasted, Some(r(2, 2, 3, 3)));
    e.recalculate_changed();
    assert_eq!(e.value(a(2, 2)).unwrap(), CellValue::Number(1.0));
    assert_eq!(e.value(a(2, 3)).unwrap(), CellValue::Text("abc".into()));
    assert_eq!(e.value(a(3, 3)).unwrap(), CellValue::Number(2.0));
    e.undo().unwrap();
    assert_eq!(e.value(a(2, 2)).unwrap(), CellValue::Empty);
}

#[test]
fn cut_moves_the_cells_once() {
    let mut e = ledger();
    let c = e.copy(&r(1, 1, 1, 2), true).unwrap();
    e.paste(&r(4, 3, 4, 3), &c.text, PasteMode::All).unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(a(1, 1)).unwrap(), CellValue::Empty);
    assert_eq!(e.value(a(4, 3)).unwrap(), CellValue::Number(1234.5));
    assert_eq!(e.value(a(4, 4)).unwrap(), CellValue::Text("Tiền điện".into()));
    // Pasting the same text again is an ordinary text paste.
    e.paste(&r(8, 1, 8, 1), &c.text, PasteMode::All).unwrap();
    assert_eq!(e.value(a(8, 1)).unwrap(), CellValue::Number(1234.5));
    assert!(!e.cell_style(a(8, 1)).unwrap().bold);
}

#[test]
fn a_larger_selection_is_filled_with_copies() {
    let mut e = ledger();
    let c = e.copy(&r(2, 2, 2, 2), false).unwrap();
    let pasted = e.paste(&r(3, 2, 5, 2), &c.text, PasteMode::All).unwrap();
    assert_eq!(pasted, Some(r(3, 2, 5, 2)));
    assert_eq!(e.formula(a(5, 2)).unwrap().as_deref(), Some("=A4*2"));
}

#[test]
fn fill_handle_continues_series_and_shifts_formulas() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "1").unwrap();
    e.set_input(a(2, 1), "2").unwrap();
    e.set_input(a(1, 2), "=A1*10").unwrap();
    e.set_input(a(2, 2), "=A2*10").unwrap();
    e.recalculate();
    e.auto_fill(&r(1, 1, 2, 2), &r(1, 1, 5, 2)).unwrap();
    e.recalculate_changed();
    assert_eq!(e.value(a(5, 1)).unwrap(), CellValue::Number(5.0));
    assert_eq!(e.formula(a(5, 2)).unwrap().as_deref(), Some("=A5*10"));
    assert_eq!(e.value(a(5, 2)).unwrap(), CellValue::Number(50.0));
    // Sideways, and a single undo step.
    e.set_input(a(8, 1), "100").unwrap();
    e.set_input(a(8, 2), "150").unwrap();
    e.auto_fill(&r(8, 1, 8, 2), &r(8, 1, 8, 4)).unwrap();
    assert_eq!(e.value(a(8, 4)).unwrap(), CellValue::Number(250.0));
    e.undo().unwrap();
    assert_eq!(e.value(a(8, 3)).unwrap(), CellValue::Empty);
}
