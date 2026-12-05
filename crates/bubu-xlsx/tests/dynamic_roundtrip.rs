//! Dynamic array formulas (fake data) survive a save: Excel must read them as
//! spilling formulas (cm="1" + metadata.xml), not as legacy ones with "@".

use std::io::Read;
use std::path::PathBuf;

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellValue};
use rust_xlsxwriter::{Formula, Workbook};

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("bubu-dyn-{tag}-{}.xlsx", std::process::id()))
}

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

fn part(path: &PathBuf, name: &str) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut entry = zip.by_name(name).ok()?;
    let mut s = String::new();
    entry.read_to_string(&mut s).unwrap();
    Some(s)
}

fn numbers(e: &Engine, col: u32, rows: u32) -> Vec<CellValue> {
    (1..=rows).map(|r| e.value(a(r, col)).unwrap()).collect()
}

/// The formulas typed in the app, with the cell each one sits in.
const TYPED: &[(u32, u32, &str)] = &[
    (1, 3, "=SORT(A1:A4)"),
    (1, 4, "=FILTER(A1:A4,A1:A4>2)"),
    (1, 5, "=UNIQUE(B1:B4)"),
    (1, 6, "=SEQUENCE(2,2)"),
    (1, 8, "=LET(x,A1:A4,x*10)"),
    (6, 1, "=LAMBDA(n,n+1)(41)"),
];

#[test]
fn formulas_typed_in_the_app_are_saved_as_dynamic_arrays() {
    let mut e = Engine::new_empty().unwrap();
    for (r, v) in [(1, "3"), (2, "1"), (3, "4"), (4, "2")] {
        e.set_input(a(r, 1), v).unwrap();
    }
    for (r, v) in [(1, "táo"), (2, "cam"), (3, "táo"), (4, "nho")] {
        e.set_input(a(r, 2), v).unwrap();
    }
    for &(r, c, f) in TYPED {
        e.set_input(a(r, c), f).unwrap();
    }
    e.recalculate();
    let saved = temp("typed");
    bubu_xlsx::save_workbook(&e, None, &saved).unwrap();

    let sheet = part(&saved, "xl/worksheets/sheet1.xml").unwrap();
    assert!(part(&saved, "xl/metadata.xml").is_some(), "metadata.xml");
    for f in [
        "_xlfn._xlws.SORT(",
        "_xlfn._xlws.FILTER(",
        "_xlfn.UNIQUE(",
        "_xlfn.SEQUENCE(",
    ] {
        assert!(sheet.contains(f), "{f}");
    }
    // Spilling formulas carry cm="1" and an array range, never an implicit "@".
    assert!(sheet.matches(r#"cm="1""#).count() >= 5, "cm=1");
    assert!(sheet.contains(r#"t="array" ref="C1:C4""#), "SORT range");
    assert!(!sheet.contains("_xlfn.SINGLE"), "no @");
    // LET and LAMBDA parameters are written the way Excel expects.
    assert!(sheet.contains("_xlfn.LET(_xlpm.x,"), "LET");
    assert!(sheet.contains("_xlfn.LAMBDA(_xlpm.n,_xlpm.n+1)(41)"), "LAMBDA");

    let mut back = Engine::open_xlsx(&saved).unwrap();
    back.recalculate();
    for &(r, c, f) in TYPED {
        assert_eq!(back.formula(a(r, c)).unwrap().as_deref(), Some(f));
    }
    let n = CellValue::Number;
    assert_eq!(numbers(&back, 3, 4), vec![n(1.0), n(2.0), n(3.0), n(4.0)]);
    assert_eq!(numbers(&back, 4, 3), vec![n(3.0), n(4.0), CellValue::Empty]);
    assert_eq!(numbers(&back, 8, 4), vec![n(30.0), n(10.0), n(40.0), n(20.0)]);
    assert_eq!(back.value(a(6, 1)).unwrap(), n(42.0));
    let _ = std::fs::remove_file(&saved);
}

#[test]
fn a_file_from_excel_keeps_its_dynamic_arrays() {
    let orig = temp("excel");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (r, v) in [5.0, 3.0, 9.0, 1.0].iter().enumerate() {
        ws.write_number(r as u32, 0, *v).unwrap();
    }
    ws.write_dynamic_array_formula(0, 2, 3, 2, Formula::new("=SORT(A1:A4,1,-1)"))
        .unwrap();
    ws.write_formula(5, 0, "=SUM(C1:C4)").unwrap();
    wb.save(&orig).unwrap();

    let mut e = Engine::open_xlsx(&orig).unwrap();
    e.recalculate();
    let n = CellValue::Number;
    assert_eq!(numbers(&e, 3, 4), vec![n(9.0), n(5.0), n(3.0), n(1.0)]);
    assert_eq!(e.value(a(6, 1)).unwrap(), n(18.0));

    let saved = temp("excel-saved");
    bubu_xlsx::save_workbook(&e, Some(&orig), &saved).unwrap();
    let sheet = part(&saved, "xl/worksheets/sheet1.xml").unwrap();
    assert!(sheet.contains(r#"cm="1""#) && sheet.contains("_xlfn._xlws.SORT("));
    let mut back = Engine::open_xlsx(&saved).unwrap();
    back.recalculate();
    assert_eq!(
        back.formula(a(1, 3)).unwrap().as_deref(),
        Some("=SORT(A1:A4,1,-1)")
    );
    assert_eq!(numbers(&back, 3, 4), vec![n(9.0), n(5.0), n(3.0), n(1.0)]);
    let _ = std::fs::remove_file(&orig);
    let _ = std::fs::remove_file(&saved);
}
