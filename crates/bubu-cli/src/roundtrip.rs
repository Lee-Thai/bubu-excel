//! `bubu-cli roundtrip`: opens a file, saves it with the engine, reopens the saved copy
//! and compares values, formulas, formatting, layout and xlsx features. Then checks the
//! saved copy with LibreOffice. Prints only counts and cell addresses; the saved copy
//! lives in a temp dir that is deleted at the end.

use std::collections::{BTreeMap, BTreeSet};

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellStyle};

use crate::tempdir::TempDir;
use crate::Options;

fn label(a: CellAddr) -> String {
    format!("Sheet#{}!{}", a.sheet + 1, a.a1())
}

/// Names of the style fields that differ (never their values).
fn style_diff(a: &CellStyle, b: &CellStyle) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut check = |name, same: bool| {
        if !same {
            out.push(name);
        }
    };
    check("font", a.font_name == b.font_name && a.font_size == b.font_size);
    check("bold/italic", a.bold == b.bold && a.italic == b.italic);
    check(
        "underline/strike",
        a.underline == b.underline && a.strike == b.strike,
    );
    check("màu chữ", a.color == b.color);
    check("màu nền", a.fill == b.fill);
    check(
        "căn lề",
        a.h_align == b.h_align && a.v_align == b.v_align && a.wrap == b.wrap,
    );
    check("định dạng số", a.num_fmt == b.num_fmt);
    check("viền", a.borders == b.borders);
    out
}

fn open(path: &std::path::Path) -> Result<Engine, String> {
    Engine::open_xlsx(path).map_err(|e| e.to_string())
}

pub fn run(opts: &Options) -> Result<bool, String> {
    let original = open(&opts.file)?;
    let tmp = TempDir::new("bubu-roundtrip").map_err(|e| e.to_string())?;
    let saved_path = tmp.path().join("saved.xlsx");
    bubu_xlsx::save_workbook(&original, Some(&opts.file), &saved_path)?;
    // BUBU_ROUNDTRIP_OUT=<path>: also keep the saved copy (to open it in Excel by hand).
    if let Ok(out) = std::env::var("BUBU_ROUNDTRIP_OUT") {
        std::fs::copy(&saved_path, &out).map_err(|e| e.to_string())?;
    }
    let saved = open(&saved_path)?;
    let mut ok = true;

    // Sheets.
    let same_names = original.sheet_names() == saved.sheet_names();
    let same_hidden = original.sheet_hidden() == saved.sheet_hidden();
    println!(
        "Sheet: {} -> {}; tên giống: {same_names}; ẩn/hiện giống: {same_hidden}",
        original.sheet_count(),
        saved.sheet_count()
    );
    ok &= same_names && same_hidden;

    // Cells: values, formulas, styles.
    let cells: BTreeSet<CellAddr> = original.cells().into_iter().chain(saved.cells()).collect();
    let (mut values, mut formulas) = (Vec::new(), Vec::new());
    let mut styles: BTreeMap<&str, Vec<CellAddr>> = BTreeMap::new();
    for &a in &cells {
        let (v1, v2) = (original.value(a), saved.value(a));
        if !matches!((&v1, &v2), (Ok(x), Ok(y)) if x.same_as(y)) {
            values.push(a);
        }
        if original.formula(a).ok() != saved.formula(a).ok() {
            formulas.push(a);
        }
        if let (Ok(s1), Ok(s2)) = (original.cell_style(a), saved.cell_style(a)) {
            for f in style_diff(&s1, &s2) {
                styles.entry(f).or_default().push(a);
            }
        }
    }
    println!("Ô so sánh: {}", cells.len());
    for (name, list) in [("giá trị", &values), ("công thức", &formulas)] {
        println!("  lệch {name}: {}", list.len());
        for a in list.iter().take(opts.limit) {
            println!("    {}", label(*a));
        }
    }
    for (name, list) in &styles {
        println!("  lệch định dạng ({name}): {}", list.len());
        for a in list.iter().take(opts.limit.min(5)) {
            println!("    {}", label(*a));
        }
    }
    ok &= values.is_empty() && formulas.is_empty() && styles.is_empty();

    // Layout: column widths, row heights, hidden rows/cols, merged cells.
    for s in 0..original.sheet_count() as u32 {
        let (l1, l2) = (
            original.sheet_layout(s).map_err(|e| e.to_string())?,
            saved.sheet_layout(s).map_err(|e| e.to_string())?,
        );
        let same = (
            l1.columns == l2.columns,
            l1.rows == l2.rows,
            l1.merged == l2.merged,
        );
        if same != (true, true, true) {
            ok = false;
            println!(
                "  Sheet#{}: cột {} -> {} (giống: {}), hàng {} -> {} (giống: {}), ô gộp {} -> {} (giống: {})",
                s + 1,
                l1.columns.len(),
                l2.columns.len(),
                same.0,
                l1.rows.len(),
                l2.rows.len(),
                same.1,
                l1.merged.len(),
                l2.merged.len(),
                same.2
            );
        }
    }

    // Xlsx features the engine may drop (counts of elements/parts, no content).
    let f1 = bubu_xlsx::package_features(&opts.file)?;
    let f2 = bubu_xlsx::package_features(&saved_path)?;
    let keys: BTreeSet<&str> = f1.keys().chain(f2.keys()).copied().collect();
    println!("Thành phần xlsx (gốc -> sau khi lưu):");
    for k in keys {
        let (a, b) = (f1.get(k).copied().unwrap_or(0), f2.get(k).copied().unwrap_or(0));
        let mark = if a == b { "" } else { "  <- khác" };
        println!("  {k}: {a} -> {b}{mark}");
    }

    // LibreOffice must open the saved copy and agree with our values.
    if crate::libreoffice::find_soffice().is_some() {
        println!("LibreOffice mở bản đã lưu:");
        let lo = Options {
            file: saved_path.clone(),
            show_values: false,
            limit: opts.limit,
        };
        ok &= crate::libreoffice::run_compare(&lo)?;
    } else {
        println!("Không có LibreOffice, bỏ qua bước mở lại bằng LibreOffice.");
    }
    drop(tmp);
    Ok(ok)
}
