//! Save round trip on a generated file (fake data): settings IronCalc drops
//! must be put back, and every XML part must stay well-formed.

use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use bubu_engine::Engine;
use bubu_model::CellAddr;
use rust_xlsxwriter::{Format, Workbook};

fn temp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("bubu-xlsx-{tag}-{}-{n}.xlsx", std::process::id()))
}

fn sample() -> PathBuf {
    let path = match std::env::var("BUBU_KEEP_SAMPLE") {
        // Keep a copy to try in the app/Excel by hand: BUBU_KEEP_SAMPLE=/tmp/mau.xlsx cargo test -p bubu-xlsx
        Ok(p) => PathBuf::from(p),
        Err(_) => temp("orig"),
    };
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Sổ & quỹ").unwrap();
    ws.write_string(0, 0, "Ngày").unwrap();
    ws.write_string(0, 1, "Số tiền").unwrap();
    for r in 1..20u32 {
        ws.write_number(r, 0, r as f64).unwrap();
        ws.write_number_with_format(r, 1, r as f64 * 1000.0, &Format::new().set_bold())
            .unwrap();
    }
    ws.write_formula(20, 1, "=SUM(B2:B20)").unwrap();
    ws.autofilter(0, 0, 19, 1).unwrap();
    ws.set_landscape();
    ws.set_margins(0.5, 0.5, 0.6, 0.6, 0.3, 0.3);
    ws.set_header("&CSổ quỹ <tháng>");
    ws.set_default_row_height(18.0);
    ws.set_column_width(1, 20).unwrap();
    ws.set_tab_color("FF0000");
    // Formatting the grid must show: merged title, fills, borders, wrap, number formats, hidden row/column.
    let title = Format::new()
        .set_bold()
        .set_font_size(14)
        .set_align(rust_xlsxwriter::FormatAlign::Center)
        .set_background_color("DDEBF7");
    ws.merge_range(22, 0, 22, 3, "Tiêu đề gộp (dữ liệu giả)", &title)
        .unwrap();
    let money = Format::new()
        .set_num_format("#,##0;[Red](#,##0)")
        .set_border(rust_xlsxwriter::FormatBorder::Thin);
    ws.write_number_with_format(23, 1, -1234567.0, &money).unwrap();
    ws.write_number_with_format(23, 2, 150000000.0, &money).unwrap();
    let acc = Format::new().set_num_format("_-* #,##0 \"₫\"_-;-* #,##0 \"₫\"_-;_-* \"-\" \"₫\"_-;_-@_-");
    ws.write_number_with_format(24, 1, 1500.0, &acc).unwrap();
    ws.write_number_with_format(24, 2, 0.0, &acc).unwrap();
    let date = Format::new().set_num_format("dd/mm/yyyy");
    ws.write_number_with_format(25, 1, 45366.0, &date).unwrap();
    let wrap = Format::new()
        .set_text_wrap()
        .set_font_color("C00000")
        .set_italic();
    ws.write_string_with_format(26, 1, "Ghi chú dài cần xuống dòng trong ô", &wrap)
        .unwrap();
    ws.set_row_hidden(27).unwrap();
    ws.write_string(27, 0, "hàng ẩn").unwrap();
    ws.set_column_hidden(4).unwrap();
    wb.add_worksheet()
        .set_name("Khác")
        .unwrap()
        .write_number(0, 0, 1.0)
        .unwrap();
    wb.save(&path).unwrap();
    path
}

fn check_xml_parts(path: &PathBuf) {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).unwrap();
        let name = entry.name().unwrap().into_owned();
        if !name.ends_with(".xml") && !name.ends_with(".rels") {
            continue;
        }
        let mut xml = String::new();
        entry.read_to_string(&mut xml).unwrap();
        let mut reader = quick_xml::Reader::from_str(&xml);
        reader.config_mut().check_end_names = true;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Eof) => break,
                Ok(_) => {}
                Err(e) => panic!("{name} is not well-formed: {e}"),
            }
        }
    }
}

#[test]
fn save_puts_back_dropped_settings() {
    let orig = sample();
    let engine = bubu_xlsx::open_workbook(&orig).unwrap();
    let saved = temp("saved");
    let report = bubu_xlsx::save_workbook(&engine, Some(&orig), &saved).unwrap();
    assert!(report.restored);

    let before = bubu_xlsx::package_features(&orig).unwrap();
    let after = bubu_xlsx::package_features(&saved).unwrap();
    for key in [
        "merged cells",
        "hidden rows/columns",
        "autofilter",
        "page setup",
        "page margins",
        "header/footer",
        "tab colours",
        "sheet default row height",
    ] {
        assert_eq!(before.get(key), after.get(key), "{key}");
        assert!(after.contains_key(key), "{key} missing in sample");
    }
    check_xml_parts(&saved);

    // Values and formulas survive and the file still opens.
    let mut reopened = Engine::open_xlsx(&saved).unwrap();
    reopened.recalculate();
    let total = CellAddr::new(0, 21, 2);
    assert_eq!(reopened.formula(total).unwrap().as_deref(), Some("=SUM(B2:B20)"));
    assert_eq!(
        reopened.value(total).unwrap(),
        bubu_model::CellValue::Number(190_000.0)
    );
    assert_eq!(
        reopened.sheet_names(),
        vec!["Sổ & quỹ".to_string(), "Khác".to_string()]
    );
    let d = bubu_xlsx::sheet_defaults(&std::fs::read(&saved).unwrap()).unwrap();
    assert_eq!(d["Sổ & quỹ"].row_height, Some(18.0));
    if std::env::var("BUBU_KEEP_SAMPLE").is_err() {
        let _ = std::fs::remove_file(&orig);
    }
    let _ = std::fs::remove_file(&saved);
}

#[test]
fn save_without_original_and_overwrite() {
    let orig = sample();
    let engine = Engine::open_xlsx(&orig).unwrap();
    // Saving over the file it was opened from.
    let report = bubu_xlsx::save_workbook(&engine, Some(&orig), &orig).unwrap();
    assert!(report.restored);
    check_xml_parts(&orig);
    assert!(Engine::open_xlsx(&orig).is_ok());
    // No original: plain engine output, still valid.
    let fresh = temp("fresh");
    let report = bubu_xlsx::save_workbook(&engine, None, &fresh).unwrap();
    assert!(!report.restored);
    check_xml_parts(&fresh);
    let dir = fresh.parent().unwrap();
    let leftovers = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".saving"))
        .count();
    assert_eq!(leftovers, 0);
    if std::env::var("BUBU_KEEP_SAMPLE").is_err() {
        let _ = std::fs::remove_file(&orig);
    }
    let _ = std::fs::remove_file(&fresh);
}

#[test]
fn new_number_formats_use_custom_ids() {
    let mut engine = Engine::new_empty().unwrap();
    for (col, fmt) in [(1, "#,##0.000"), (2, "General"), (3, "0.0%")] {
        let addr = CellAddr::new(0, 1, col);
        engine.set_input(addr, "1234.5").unwrap();
        let patch = bubu_model::StylePatch {
            num_fmt: Some(fmt.into()),
            ..Default::default()
        };
        engine
            .apply_style(&[bubu_model::CellRange::new(0, 1, col, 1, col)], &patch)
            .unwrap();
    }
    let path = temp("numfmt");
    bubu_xlsx::save_workbook(&engine, None, &path).unwrap();
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
    let mut styles = String::new();
    zip.by_name("xl/styles.xml")
        .unwrap()
        .read_to_string(&mut styles)
        .unwrap();
    let _ = std::fs::remove_file(&path);
    // Excel reserves ids below 164 for built-in formats; "General" is built-in (id 0).
    let ids: Vec<i32> = styles
        .split("<numFmt ")
        .skip(1)
        .map(|s| s.split('"').nth(1).unwrap().parse().unwrap())
        .collect();
    assert!(!ids.is_empty());
    assert!(ids.iter().all(|&id| id >= 164), "custom ids: {ids:?}");
    assert!(!styles.to_lowercase().contains("formatcode=\"general\""));
}
