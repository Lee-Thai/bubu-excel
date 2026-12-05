//! Opening an .xls made by LibreOffice from a fake workbook: values, formulas,
//! dates and merged cells come through. Needs LibreOffice, so it only runs
//! when asked: `cargo test -p bubu-xlsx --test xls_open -- --ignored`
//! (BUBU_SOFFICE gives the soffice path if it is not found).

use std::path::PathBuf;
use std::process::Command;

use bubu_model::{CellAddr, CellValue};
use rust_xlsxwriter::{Format, Workbook};

fn soffice() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("BUBU_SOFFICE") {
        return Some(PathBuf::from(p));
    }
    [
        "/Applications/LibreOffice.app/Contents/MacOS/soffice",
        "/usr/bin/soffice",
        "C:\\Program Files\\LibreOffice\\program\\soffice.exe",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
}

#[test]
#[ignore = "needs LibreOffice"]
fn opens_values_formulas_dates_and_merges() {
    let soffice = soffice().expect("LibreOffice not found (set BUBU_SOFFICE)");
    let dir = std::env::temp_dir().join(format!("bubu-xls-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let xlsx = dir.join("so.xlsx");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sổ cái").unwrap();
    ws.merge_range(0, 0, 0, 2, "SỔ CÁI – dữ liệu giả", &Format::new())
        .unwrap();
    ws.write_string(1, 0, "001").unwrap();
    ws.write_number(1, 1, 1500.0).unwrap();
    ws.write_formula(1, 2, "=B2*2").unwrap();
    let date = Format::new().set_num_format("dd/mm/yyyy");
    ws.write_number_with_format(2, 1, 46000.0, &date).unwrap();
    ws.write_formula(2, 2, "=SUM(B2:B2)+C2").unwrap();
    let other = wb.add_worksheet();
    other.write_formula(0, 0, "='Sổ cái'!B2+1").unwrap();
    wb.save(&xlsx).unwrap();
    let status = Command::new(&soffice)
        .args(["--headless", "--convert-to", "xls", "--outdir"])
        .arg(&dir)
        .arg(&xlsx)
        .status()
        .unwrap();
    assert!(status.success());

    let (e, report) = bubu_xlsx::open_xls(&dir.join("so.xls")).unwrap();
    assert_eq!(report.formulas_as_values, 0);
    assert_eq!(e.sheet_names()[0], "Sổ cái");
    let v = |s, r, c| e.value(CellAddr::new(s, r, c)).unwrap();
    assert_eq!(v(0, 1, 1), CellValue::Text("SỔ CÁI – dữ liệu giả".into()));
    assert_eq!(v(0, 2, 1), CellValue::Text("001".into()));
    assert_eq!(v(0, 2, 3), CellValue::Number(3000.0));
    assert_eq!(v(0, 3, 3), CellValue::Number(4500.0));
    assert_eq!(v(1, 1, 1), CellValue::Number(1501.0));
    assert_eq!(
        e.formula(CellAddr::new(0, 2, 3)).unwrap().as_deref(),
        Some("=B2*2")
    );
    assert_eq!(e.display_text(CellAddr::new(0, 3, 2)).unwrap(), "09/12/2025");
    assert_eq!(e.sheet_layout(0).unwrap().merged.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}
