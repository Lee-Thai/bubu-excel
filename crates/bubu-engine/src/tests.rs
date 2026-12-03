use super::*;

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

#[test]
fn evaluates_formula() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "2").unwrap();
    e.set_input(a(2, 1), "3").unwrap();
    e.set_input(a(3, 1), "=SUM(A1:A2)*2").unwrap();
    e.recalculate();
    assert_eq!(e.value(a(3, 1)).unwrap(), CellValue::Number(10.0));
    assert_eq!(e.formula(a(3, 1)).unwrap().as_deref(), Some("=SUM(A1:A2)*2"));
    assert_eq!(e.formula(a(1, 1)).unwrap(), None);
}

#[test]
fn errors_and_text() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "=1/0").unwrap();
    e.set_input(a(2, 1), "Công nợ").unwrap();
    e.set_input(a(3, 1), "#N/A").unwrap();
    e.set_input(a(4, 1), "'#N/A").unwrap();
    e.recalculate();
    assert_eq!(e.value(a(1, 1)).unwrap(), CellValue::Error(ErrorKind::Div0));
    assert_eq!(e.value(a(2, 1)).unwrap(), CellValue::Text("Công nợ".into()));
    assert_eq!(e.value(a(3, 1)).unwrap(), CellValue::Error(ErrorKind::Na));
    assert_eq!(e.value(a(4, 1)).unwrap(), CellValue::Text("#N/A".into()));
}

#[test]
fn last_cell_of_sheet() {
    // Target limits: 1,048,576 rows x 16,384 columns (XFD1048576).
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1_048_576, 16_384), "7").unwrap();
    e.set_input(a(1, 1), "=XFD1048576+1").unwrap();
    e.recalculate();
    assert_eq!(e.value(a(1, 1)).unwrap(), CellValue::Number(8.0));
}

#[test]
fn whole_column_sum() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(7, 4), "5").unwrap();
    e.set_input(a(9, 4), "6").unwrap();
    e.set_input(a(1, 1), "=SUM(D7:D1048576)").unwrap();
    e.set_input(a(2, 1), "=SUM(D:D)").unwrap();
    e.recalculate();
    assert_eq!(e.value(a(1, 1)).unwrap(), CellValue::Number(11.0));
    assert_eq!(e.value(a(2, 1)).unwrap(), CellValue::Number(11.0));
}

#[test]
fn function_support() {
    assert!(Engine::supports_function("SUMIFS"));
    assert!(Engine::supports_function("VLOOKUP"));
    assert!(!Engine::supports_function("KHONGCOHAMNAY"));
}

#[test]
fn range_read_clear_and_stats() {
    use bubu_model::CellRange;
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(2, 2), "10").unwrap();
    e.set_input(a(3, 2), "20").unwrap();
    e.set_input(a(4, 2), "Nguyễn Văn Á").unwrap();
    e.set_input(a(5, 2), "=B2+B3").unwrap();
    e.set_input(a(500_000, 2), "5").unwrap();
    e.recalculate();

    let visible = CellRange::new(0, 1, 1, 10, 5);
    let cells = e.cells_in(&visible).unwrap();
    assert_eq!(cells, vec![a(2, 2), a(3, 2), a(4, 2), a(5, 2)]);
    assert_eq!(e.display_text(a(5, 2)).unwrap(), "30");
    assert_eq!(e.input_text(a(5, 2)).unwrap(), "=B2+B3");
    assert_eq!(e.input_text(a(9, 9)).unwrap(), "");

    // Whole column B: only visits existing cells, including one at row 500,000.
    let col_b = CellRange::new(0, 1, 2, 1_048_576, 2);
    let s = e.stats(&[col_b, visible]).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.numeric_count, 4);
    assert_eq!(s.sum, 65.0);
    assert_eq!(s.average(), Some(16.25));

    e.clear_range(&CellRange::new(0, 2, 2, 3, 2)).unwrap();
    e.recalculate();
    assert_eq!(e.value(a(2, 2)).unwrap(), CellValue::Empty);
    assert_eq!(e.value(a(5, 2)).unwrap(), CellValue::Number(0.0));
}
