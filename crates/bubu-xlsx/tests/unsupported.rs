//! Parts Bubu cannot keep are found when a file is opened, so the app can warn
//! before a save drops them (fake data only).

use std::path::PathBuf;

use rust_xlsxwriter::{Chart, ChartType, Note, Table, Workbook};

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("bubu-unsupported-{tag}-{}.xlsx", std::process::id()))
}

#[test]
fn finds_parts_a_save_would_drop() {
    let path = temp("rich");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for r in 0..5u32 {
        ws.write_number(r, 0, f64::from(r)).unwrap();
    }
    let mut chart = Chart::new(ChartType::Column);
    chart.add_series().set_values("Sheet1!$A$1:$A$5");
    ws.insert_chart(1, 4, &chart).unwrap();
    ws.insert_note(0, 0, &Note::new("ghi chú giả")).unwrap();
    ws.add_table(10, 0, 13, 2, &Table::new()).unwrap();
    ws.protect();
    wb.save(&path).unwrap();

    let found = bubu_xlsx::unsupported_parts(&path).unwrap();
    assert_eq!(found, ["charts", "comments", "tables", "protection"]);

    // They really are lost by a save, which is why the app warns.
    let saved = temp("rich-saved");
    let engine = bubu_xlsx::open_workbook(&path).unwrap();
    bubu_xlsx::save_workbook(&engine, Some(&path), &saved).unwrap();
    assert!(bubu_xlsx::unsupported_parts(&saved).unwrap().is_empty());
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(&saved);
}

#[test]
fn plain_ledger_has_nothing_unsupported() {
    let path = temp("plain");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Sổ chi tiết").unwrap();
    ws.write_url(1, 0, "https://example.com").unwrap();
    ws.merge_range(2, 0, 2, 3, "Gộp", &Default::default()).unwrap();
    wb.save(&path).unwrap();
    assert!(bubu_xlsx::unsupported_parts(&path).unwrap().is_empty());
    let _ = std::fs::remove_file(&path);
}
