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
    // Giới hạn mục tiêu: 1.048.576 hàng x 16.384 cột (XFD1048576).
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
