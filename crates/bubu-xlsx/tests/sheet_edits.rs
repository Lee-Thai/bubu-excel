//! Saving after sheet edits (rename, move, add, tab colour) keeps each sheet's
//! settings from the original file. Generated file with fake data.

use std::io::Read;
use std::path::{Path, PathBuf};

use bubu_engine::Engine;
use rust_xlsxwriter::Workbook;

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("bubu-sheets-{tag}-{}.xlsx", std::process::id()))
}

fn sample(path: &Path) {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Sổ").unwrap();
    for r in 0..10u32 {
        ws.write_number(r, 0, r as f64).unwrap();
    }
    ws.autofilter(0, 0, 9, 0).unwrap();
    ws.set_landscape();
    ws.set_tab_color("FF0000");
    wb.add_worksheet()
        .set_name("Khác")
        .unwrap()
        .write_number(0, 0, 1.0)
        .unwrap();
    wb.save(path).unwrap();
}

/// XML of the worksheet called `name` in the saved package.
fn sheet_xml(path: &Path, name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut read = |part: &str| {
        let mut s = String::new();
        zip.by_name(part).unwrap().read_to_string(&mut s).unwrap();
        s
    };
    let workbook = read("xl/workbook.xml");
    let rels = read("xl/_rels/workbook.xml.rels");
    let rid = workbook
        .split("<sheet ")
        .skip(1)
        .find(|s| s.contains(&format!("name=\"{name}\"")))
        .and_then(|s| s.split("r:id=\"").nth(1))
        .map(|s| s.split('"').next().unwrap().to_string())
        .expect("sheet in workbook.xml");
    let target = rels
        .split("<Relationship ")
        .find(|s| s.contains(&format!("Id=\"{rid}\"")))
        .and_then(|s| s.split("Target=\"").nth(1))
        .map(|s| s.split('"').next().unwrap().trim_start_matches('/').to_string())
        .unwrap();
    let part = if target.starts_with("xl/") {
        target
    } else {
        format!("xl/{target}")
    };
    read(&part)
}

#[test]
fn renamed_moved_and_new_sheets_keep_their_settings() {
    let orig = temp("orig");
    sample(&orig);
    let mut e = bubu_xlsx::open_workbook(&orig).unwrap();
    e.rename_sheet(0, "Sổ mới").unwrap();
    e.set_sheet_color(0, Some("#00FF00")).unwrap();
    let added = e.add_sheet(1).unwrap();
    e.set_sheet_color(added, Some("#0000FF")).unwrap();
    e.move_sheet(added, 0).unwrap();
    e.set_sheet_color(2, None).unwrap(); // "Khác" had no colour; stays without one

    let saved = temp("saved");
    bubu_xlsx::save_workbook(&e, Some(&orig), &saved).unwrap();
    let names: Vec<String> = Engine::open_xlsx(&saved)
        .unwrap()
        .sheets()
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["Sheet1", "Sổ mới", "Khác"]);

    let renamed = sheet_xml(&saved, "Sổ mới");
    assert!(renamed.contains("<autoFilter"), "autofilter kept after rename");
    assert!(
        renamed.contains("orientation=\"landscape\""),
        "page setup kept after rename"
    );
    assert!(renamed.contains("<tabColor rgb=\"FF00FF00\"/>"));
    assert!(!renamed.contains("FFFF0000"));
    assert!(sheet_xml(&saved, "Sheet1").contains("<tabColor rgb=\"FF0000FF\"/>"));
    assert!(!sheet_xml(&saved, "Khác").contains("<tabColor"));

    let _ = std::fs::remove_file(&orig);
    let _ = std::fs::remove_file(&saved);
}

#[test]
fn filter_settings_survive_save_and_reopen() {
    use bubu_model::CellRange;
    use std::collections::BTreeSet;

    let orig = temp("filter-orig");
    sample(&orig);
    let mut e = bubu_xlsx::open_workbook(&orig).unwrap();
    assert_eq!(e.auto_filter(0).unwrap().range, CellRange::new(0, 1, 1, 10, 1));
    // Row 1 (showing 0) is the header; hide the rows showing 3 and 5 (rows 4 and 6).
    e.filter_column(0, 1, BTreeSet::from(["3".to_string(), "5".to_string()]))
        .unwrap();
    let saved = temp("filter-saved");
    bubu_xlsx::save_workbook(&e, Some(&orig), &saved).unwrap();

    let back = bubu_xlsx::open_workbook(&saved).unwrap();
    let f = back.auto_filter(0).unwrap();
    assert_eq!(f.range, CellRange::new(0, 1, 1, 10, 1));
    assert_eq!(
        f.hidden.get(&1),
        Some(&BTreeSet::from(["3".to_string(), "5".to_string()]))
    );
    let hidden: Vec<i32> = (2..=10)
        .filter(|&r| {
            back.sheet_layout(0)
                .unwrap()
                .rows
                .iter()
                .any(|a| a.first <= r as u32 && r as u32 <= a.last && a.hidden)
        })
        .collect();
    assert_eq!(hidden, [4, 6]);

    // Turning the filter off leaves no autoFilter in the saved sheet.
    let mut e = back;
    e.set_auto_filter(0, None).unwrap();
    bubu_xlsx::save_workbook(&e, Some(&saved), &saved).unwrap();
    assert!(!sheet_xml(&saved, "Sổ").contains("<autoFilter"));

    let _ = std::fs::remove_file(&orig);
    let _ = std::fs::remove_file(&saved);
}

#[test]
fn whole_row_format_survives_save() {
    use bubu_model::{CellAddr, CellRange, StylePatch};

    let path = temp("row-style");
    let mut e = Engine::new_empty().unwrap();
    e.set_input(CellAddr::new(0, 2, 1), "Tổng").unwrap();
    let bold = StylePatch {
        bold: Some(true),
        ..Default::default()
    };
    e.apply_style(&[CellRange::new(0, 2, 1, 2, 16_384)], &bold)
        .unwrap();
    bubu_xlsx::save_workbook(&e, None, &path).unwrap();

    let mut back = bubu_xlsx::open_workbook(&path).unwrap();
    back.set_input(CellAddr::new(0, 2, 9), "5").unwrap();
    assert!(back.cell_style(CellAddr::new(0, 2, 9)).unwrap().bold);
    assert!(!back.cell_style(CellAddr::new(0, 3, 9)).unwrap().bold);
    let _ = std::fs::remove_file(&path);
}
