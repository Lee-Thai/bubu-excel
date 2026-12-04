//! Text with Vietnamese diacritics in text and lookup functions (Sprint 5), on fake data:
//! the engine must give Excel's results, and match LibreOffice cell by cell
//! (that part is skipped when LibreOffice is not installed, e.g. on CI).

use std::path::PathBuf;
use std::process::Command;

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellValue};
use rust_xlsxwriter::Workbook;

const NAMES: [&str; 6] = [
    "Nguyễn Văn An",
    "trần thị Ánh",
    "Đặng Đức",
    "hà nội",
    "Hà Giang",
    "Lê Ưu",
];

/// (formula, Excel's result as Excel shows it).
const CASES: [(&str, &str); 22] = [
    ("=UPPER(A1)", "NGUYỄN VĂN AN"),
    ("=LOWER(A3)", "đặng đức"),
    ("=PROPER(A2)", "Trần Thị Ánh"),
    ("=LEN(A3)", "8"),
    ("=LEFT(A3,1)", "Đ"),
    ("=RIGHT(A1,3)", " An"),
    ("=MID(A2,6,3)", "thị"),
    ("=FIND(\"Đ\",A3)", "1"),
    ("=FIND(\"đ\",A3)", "#VALUE!"),
    ("=SEARCH(\"đức\",A3)", "6"),
    ("=SEARCH(\"ánh\",A2)", "10"),
    ("=SUBSTITUTE(A1,\"Văn\",\"Thị\")", "Nguyễn Thị An"),
    ("=EXACT(\"Đức\",\"đức\")", "FALSE"),
    ("=\"Đức\"=\"đức\"", "TRUE"),
    ("=MATCH(\"HÀ NỘI\",A1:A6,0)", "4"),
    ("=MATCH(\"ha noi\",A1:A6,0)", "#N/A"),
    ("=COUNTIF(A1:A6,\"hà*\")", "2"),
    ("=COUNTIF(A1:A6,\"*đức\")", "1"),
    ("=VLOOKUP(\"lê ưu\",A1:B6,2,0)", "6"),
    ("=TRIM(\"  Lê   Ưu \")", "Lê Ưu"),
    ("=CONCATENATE(A5,\" - \",A6)", "Hà Giang - Lê Ưu"),
    ("=REPT(\"đ\",3)", "đđđ"),
];

fn sample() -> PathBuf {
    let path = std::env::temp_dir().join(format!("bubu-vi-text-{}.xlsx", std::process::id()));
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (r, name) in NAMES.iter().enumerate() {
        ws.write_string(r as u32, 0, *name).unwrap();
        ws.write_number(r as u32, 1, (r + 1) as f64).unwrap();
    }
    for (r, (formula, _)) in CASES.iter().enumerate() {
        ws.write_formula(r as u32, 3, *formula).unwrap();
    }
    wb.save(&path).unwrap();
    path
}

fn shown(v: CellValue) -> String {
    match v {
        CellValue::Text(s) => s,
        CellValue::Number(n) => n.to_string(),
        CellValue::Bool(b) => if b { "TRUE" } else { "FALSE" }.into(),
        CellValue::Error(e) => e.code().into(),
        CellValue::Empty => String::new(),
    }
}

fn has_libreoffice() -> bool {
    std::env::var("BUBU_SOFFICE").is_ok()
        || [
            "/Applications/LibreOffice.app/Contents/MacOS/soffice",
            "/usr/bin/soffice",
        ]
        .iter()
        .any(|p| std::path::Path::new(p).exists())
}

#[test]
fn text_functions_handle_diacritics_like_excel() {
    let path = sample();
    let mut engine = Engine::open_xlsx(&path).unwrap();
    engine.recalculate();
    let mut wrong = Vec::new();
    for (r, (formula, want)) in CASES.iter().enumerate() {
        let got = shown(engine.value(CellAddr::new(0, r as u32 + 1, 4)).unwrap());
        if got != *want {
            wrong.push(format!("{formula}: {got} (Excel: {want})"));
        }
    }

    // The same cells recalculated by LibreOffice.
    let compared = has_libreoffice().then(|| {
        Command::new(env!("CARGO_BIN_EXE_bubu-cli"))
            .args(["compare", path.to_str().unwrap()])
            .output()
            .unwrap()
    });
    std::fs::remove_file(&path).ok();

    assert!(wrong.is_empty(), "differs from Excel:\n{}", wrong.join("\n"));
    match compared {
        Some(out) => {
            eprintln!("{}", String::from_utf8_lossy(&out.stdout));
            assert!(
                out.status.success(),
                "differs from LibreOffice:\n{}",
                String::from_utf8_lossy(&out.stdout)
            )
        }
        None => eprintln!("LibreOffice not installed: skipped the comparison"),
    }
}
