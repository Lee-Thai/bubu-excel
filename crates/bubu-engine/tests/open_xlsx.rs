//! Opens xlsx files generated with fake data (never fixtures/) and checks the
//! Sprint 2 cases: several sheets, hidden sheet, sheet names with diacritics and
//! spaces, tax codes as text with a leading 0, the _xlfn prefix, whole columns, circular refs.
//!
//! Set BUBU_KEEP_SAMPLE=<path.xlsx> to keep the sample file, then run
//! `bubu-cli compare` on it to compare with LibreOffice.

use std::path::PathBuf;

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellValue, ErrorKind};
use rust_xlsxwriter::{Formula, Workbook, XlsxError};

fn build(path: &std::path::Path) -> Result<(), XlsxError> {
    let mut wb = Workbook::new();

    // Sheet 1: price list, name with diacritics and spaces.
    let gia = wb.add_worksheet().set_name("Bảng giá T1")?;
    gia.write(0, 0, "Mã")?;
    gia.write(0, 1, "Đơn giá")?;
    for (i, (code, price)) in [("SP01", 1200.0), ("SP02", 3500.5), ("SP03", 99.0)]
        .iter()
        .enumerate()
    {
        gia.write(i as u32 + 1, 0, *code)?;
        gia.write(i as u32 + 1, 1, *price)?;
    }

    // Sheet 2: short name 'T1' (looks like a cell reference), fake customer data.
    let t1 = wb.add_worksheet().set_name("T1")?;
    t1.write(5, 1, 42.0)?; // B6
    t1.write(0, 0, "0101234567")?; // tax code as text, with a leading 0
    t1.write(1, 0, 45658.0)?; // date 2025-01-01 as a number

    // Sheet 3: hidden.
    let an = wb.add_worksheet().set_name("Ẩn")?;
    an.set_hidden(true);
    an.write(0, 0, 7.0)?;

    // Sheet 4: detail ledger using the main functions.
    let so = wb.add_worksheet().set_name("Sổ chi tiết")?;
    let items = [
        ("SP02", 3.0, "Nhập"),
        ("SP01", 10.0, "Xuất"),
        ("SP09", 1.0, "Nhập"),
        ("SP03", 4.0, "Nhập"),
    ];
    for (i, (code, qty, kind)) in items.iter().enumerate() {
        let r = i as u32 + 6; // from row 7
        so.write(r, 0, *code)?;
        so.write(r, 1, *qty)?;
        so.write(r, 2, *kind)?;
        let n = r + 1;
        so.write(
            r,
            3,
            Formula::new(format!(
                "=_xlfn.IFNA(VLOOKUP(A{n},'Bảng giá T1'!$A:$B,2,FALSE),0)"
            )),
        )?;
        so.write(r, 4, Formula::new(format!("=ROUND(B{n}*D{n}/3,2)")))?;
        so.write(r, 5, Formula::new(format!("=IFERROR(1/(B{n}-1),\"chia 0\")")))?;
        so.write(r, 6, Formula::new("=ROW()"))?;
    }
    let f = |s: &str| Formula::new(s);
    so.write(0, 8, f("=SUM(E7:E1048576)"))?; // I1: open-ended range
    so.write(0, 9, f("=COUNTIF(C:C,\"Nhập\")"))?; // J1: whole column
    so.write(0, 10, f("=SUMIF(C:C,\"Nhập\",B:B)"))?; // K1
    so.write(0, 11, f("=SUMIFS(B:B,C:C,\"Nhập\",B:B,\">2\")"))?; // L1
    so.write(0, 12, f("=COUNTIFS(C:C,\"Nhập\",A:A,\"SP0*\")"))?; // M1
    so.write(0, 13, f("=IF('T1'!B6>40,\"lớn\",\"nhỏ\")"))?; // N1
    so.write(0, 14, f("=HLOOKUP(\"Đơn giá\",'Bảng giá T1'!A1:B4,3,FALSE)"))?; // O1
    so.write(0, 15, f("=INDEX('Bảng giá T1'!B2:B4,3)"))?; // P1
    so.write(0, 16, f("=MONTH(T1!A2)"))?; // Q1
    so.write(0, 17, f("=TODAY()>45000"))?; // R1
    so.write(0, 18, f("=Ẩn!A1*2"))?; // S1: reads the hidden sheet
    so.write(0, 19, f("=T1!A1"))?; // T1: tax code through a formula
    so.write(1, 20, f("=V2+1"))?; // U2 -> V2 -> U2: circular
    so.write(1, 21, f("=U2+1"))?;
    so.write(1, 22, f("=1/0"))?; // W2
    so.write(1, 23, f("=NOPE(1)"))?; // X2: unknown function
    wb.save(path)
}

/// Unique temp path per call: tests run in parallel threads of one process.
fn temp_xlsx(tag: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    std::env::temp_dir().join(format!("bubu-{tag}-{}-{n}.xlsx", std::process::id()))
}

fn sample() -> (PathBuf, Engine) {
    let path = match std::env::var_os("BUBU_KEEP_SAMPLE") {
        Some(p) => PathBuf::from(p),
        None => temp_xlsx("sample"),
    };
    build(&path).unwrap();
    let mut e = Engine::open_xlsx(&path).unwrap();
    e.recalculate();
    if std::env::var_os("BUBU_KEEP_SAMPLE").is_none() {
        let _ = std::fs::remove_file(&path);
    }
    (path, e)
}

fn v(e: &Engine, sheet: u32, row: u32, col: u32) -> CellValue {
    e.value(CellAddr::new(sheet, row, col)).unwrap()
}

#[test]
fn sheets_names_and_hidden() {
    let (_, e) = sample();
    assert_eq!(e.sheet_names(), ["Bảng giá T1", "T1", "Ẩn", "Sổ chi tiết"]);
    assert_eq!(e.sheet_hidden(), [false, false, true, false]);
}

#[test]
fn text_with_leading_zero_stays_text() {
    let (_, e) = sample();
    assert_eq!(v(&e, 1, 1, 1), CellValue::Text("0101234567".into()));
    assert_eq!(v(&e, 3, 1, 20), CellValue::Text("0101234567".into()));
}

#[test]
fn main_functions() {
    let (_, e) = sample();
    let n = |row, col| match v(&e, 3, row, col) {
        CellValue::Number(x) => x,
        other => panic!("ô {row},{col}: {other:?}"),
    };
    // Column D: looked-up price (SP09 is missing -> IFNA returns 0).
    assert_eq!([n(7, 4), n(8, 4), n(9, 4), n(10, 4)], [3500.5, 1200.0, 0.0, 99.0]);
    // Column E: ROUND(B*D/3, 2).
    assert_eq!(
        [n(7, 5), n(8, 5), n(9, 5), n(10, 5)],
        [3500.5, 4000.0, 0.0, 132.0]
    );
    assert_eq!(v(&e, 3, 9, 6), CellValue::Text("chia 0".into()));
    assert_eq!(n(7, 6), 0.5);
    assert_eq!(n(10, 7), 10.0);
    assert_eq!(n(1, 9), 3500.5 + 4000.0 + 132.0);
    assert_eq!(n(1, 10), 3.0);
    assert_eq!(n(1, 11), 8.0);
    assert_eq!(n(1, 12), 7.0);
    assert_eq!(n(1, 13), 3.0);
    assert_eq!(v(&e, 3, 1, 14), CellValue::Text("lớn".into()));
    assert_eq!(n(1, 15), 3500.5);
    assert_eq!(n(1, 16), 99.0);
    assert_eq!(n(1, 17), 1.0);
    assert_eq!(v(&e, 3, 1, 18), CellValue::Bool(true));
    assert_eq!(n(1, 19), 14.0);
}

#[test]
fn xlfn_prefix_is_hidden_from_user() {
    let (_, e) = sample();
    let f = e.formula(CellAddr::new(3, 7, 4)).unwrap().unwrap();
    assert!(f.starts_with("=IFNA("), "{f}");
}

#[test]
fn excel_errors_and_circular_reference() {
    let (_, e) = sample();
    assert_eq!(v(&e, 3, 2, 21), CellValue::Error(ErrorKind::Circ));
    assert_eq!(v(&e, 3, 2, 22), CellValue::Error(ErrorKind::Circ));
    assert_eq!(v(&e, 3, 2, 23), CellValue::Error(ErrorKind::Div0));
    assert_eq!(v(&e, 3, 2, 24), CellValue::Error(ErrorKind::Name));
}

/// Self-check on open: the wrong value Excel saved in B1 must be detected;
/// the TODAY() cell and its dependents are skipped.
#[test]
fn compare_with_saved_excel_values() {
    let path = temp_xlsx("verify");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write(0, 0, 2.0).unwrap();
    ws.write(0, 1, Formula::new("=A1*2").set_result("999")).unwrap(); // Excel saved 999, correct is 4
    ws.write(0, 2, Formula::new("=TODAY()").set_result("1")).unwrap();
    ws.write(0, 3, Formula::new("=C1+1").set_result("2")).unwrap();
    ws.write(0, 4, Formula::new("=A1+1").set_result("3")).unwrap(); // correct
    ws.write(0, 5, Formula::new("=0.1+0.2").set_result("0.3"))
        .unwrap(); // rounding noise
    wb.save(&path).unwrap();

    let mut e = Engine::open_xlsx(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let saved = e.saved_formula_values().unwrap();
    assert_eq!(
        v(&e, 0, 1, 2),
        CellValue::Number(999.0),
        "phải hiện giá trị Excel đã lưu trước khi tính"
    );
    e.recalculate();
    let m = e.compare_with_saved(&saved).unwrap();
    assert_eq!(m.len(), 1, "{m:?}");
    assert_eq!(m[0].addr, CellAddr::new(0, 1, 2));
    assert_eq!(m[0].excel, CellValue::Number(999.0));
    assert_eq!(m[0].engine, CellValue::Number(4.0));
}
