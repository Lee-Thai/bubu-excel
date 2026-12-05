//! An .xlsm opens and saves as a plain .xlsx: the macros are dropped and the
//! package no longer says it holds them (fake data, fake VBA project).

use std::io::Read;

use bubu_model::CellAddr;
use bubu_xlsx::{open_workbook, save_workbook};
use rust_xlsxwriter::Workbook;

#[test]
fn saves_an_xlsm_without_macros() {
    let dir = std::env::temp_dir().join(format!("bubu-xlsm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let vba = dir.join("vbaProject.bin");
    std::fs::write(&vba, b"not a real VBA project").unwrap();
    let (src, out) = (dir.join("in.xlsm"), dir.join("out.xlsx"));
    let mut wb = Workbook::new();
    wb.add_vba_project(&vba).unwrap();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Tiền mặt").unwrap();
    ws.write_number(1, 0, 1500.0).unwrap();
    wb.save(&src).unwrap();

    let e = open_workbook(&src).unwrap();
    assert_eq!(e.display_text(CellAddr::new(0, 2, 1)).unwrap(), "1500");
    save_workbook(&e, Some(&src), &out).unwrap();

    let mut zip = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
    let names: Vec<String> = zip.file_names().map(|n| n.unwrap().to_string()).collect();
    assert!(names.iter().all(|n| !n.contains("vbaProject")), "{names:?}");
    let mut types = String::new();
    zip.by_name("[Content_Types].xml")
        .unwrap()
        .read_to_string(&mut types)
        .unwrap();
    assert!(!types.contains("macroEnabled"), "{types}");
    assert!(!types.contains("vbaProject"));
    let again = open_workbook(&out).unwrap();
    assert_eq!(again.display_text(CellAddr::new(0, 1, 1)).unwrap(), "Tiền mặt");
    let _ = std::fs::remove_dir_all(&dir);
}
