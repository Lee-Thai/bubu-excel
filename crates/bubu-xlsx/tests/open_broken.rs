//! Opening a damaged or non-xlsx file fails cleanly and never touches the file (Sprint 5).

use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use rust_xlsxwriter::Workbook;

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("bubu-broken-{tag}-{}.xlsx", std::process::id()))
}

/// A valid workbook (fake data), as bytes.
fn valid_bytes() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for r in 0..50u32 {
        ws.write_number(r, 0, r as f64).unwrap();
        ws.write_string(r, 1, "Tiền mặt").unwrap();
    }
    wb.save_to_buffer().unwrap()
}

/// A zip that is a valid archive but not a workbook.
fn zip_without_workbook() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    zip.start_file("hello.txt", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"not a workbook").unwrap();
    zip.finish().unwrap();
    out.into_inner()
}

/// A real workbook whose first sheet's XML is cut off.
fn broken_sheet_xml(valid: &[u8]) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(valid)).unwrap();
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).unwrap();
        let name = part.name().unwrap().to_string();
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut part, &mut data).unwrap();
        if name == "xl/worksheets/sheet1.xml" {
            data.truncate(data.len() / 2);
        }
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

#[test]
fn broken_files_fail_to_open_and_stay_unchanged() {
    let valid = valid_bytes();
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", Vec::new()),
        ("text", b"day khong phai file excel".to_vec()),
        ("truncated", valid[..valid.len() / 2].to_vec()),
        ("not-workbook", zip_without_workbook()),
        ("broken-xml", broken_sheet_xml(&valid)),
    ];
    for (tag, bytes) in cases {
        let path = temp(tag);
        std::fs::write(&path, &bytes).unwrap();
        let opened = catch_unwind(AssertUnwindSafe(|| bubu_xlsx::open_workbook(&path)));
        let after = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).ok();
        assert!(
            matches!(opened, Ok(Err(_))),
            "{tag}: should fail with an error, not open or panic"
        );
        assert_eq!(after, bytes, "{tag}: the file must not change");
    }
}
