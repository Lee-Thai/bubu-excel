//! The function table of bubu-functions, recalculated by LibreOffice and by the engine:
//! every case LibreOffice computes like Excel must give the same value in both.
//! Skipped when LibreOffice is not installed (e.g. on CI). Only made-up data.
//!
//! `BUBU_FN_TABLE=1 cargo test -p bubu-cli --test functions_vs_libreoffice -- --nocapture`
//! also prints every case: group, formula, Excel, engine, LibreOffice.

use std::path::{Path, PathBuf};
use std::process::Command;

use bubu_engine::Engine;
use bubu_functions::dynamic::{evaluate_spills, spill_anchor, spill_cells, SPILLS};
use bubu_functions::{data, groups, matches, shown, Data, FORMULA_COLUMN};
use bubu_model::{CellAddr, CellValue, ErrorKind};
use calamine::{open_workbook_auto, Reader};
use rust_xlsxwriter::{Formula, Workbook};

/// Makes LibreOffice recalculate formulas when it opens the file.
const RECALC_PROFILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<item oor:path="/org.openoffice.Office.Calc/Formula/Load"><prop oor:name="OOXMLRecalcMode" oor:op="fuse"><value>0</value></prop></item>
</oor:items>
"#;

fn soffice() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("BUBU_SOFFICE") {
        return Some(PathBuf::from(p));
    }
    [
        "/Applications/LibreOffice.app/Contents/MacOS/soffice",
        r"C:\Program Files\LibreOffice\program\soffice.exe",
        "/usr/bin/soffice",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
}

/// The made-up data, `formulas` in column F and, with `spills`, every spill
/// formula at its anchor as an Excel 365 dynamic array.
fn write_book(path: &Path, formulas: &[&str], spills: bool) {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (row, col, value) in data() {
        let (r, c) = (row - 1, (col - 1) as u16);
        match value {
            Data::Number(n) => ws.write_number(r, c, n).unwrap(),
            Data::Text(t) => ws.write_string(r, c, t).unwrap(),
        };
    }
    for (i, f) in formulas.iter().enumerate() {
        ws.write_formula(i as u32, (FORMULA_COLUMN - 1) as u16, Formula::new(*f))
            .unwrap();
    }
    if spills {
        for (i, spill) in SPILLS.iter().enumerate() {
            let (row, col) = spill_anchor(i);
            let (r, c) = (row - 1, (col - 1) as u16);
            let height = spill.excel.len() as u32;
            let width = spill.excel.iter().map(|r| r.len()).max().unwrap_or(1) as u16;
            ws.write_dynamic_array_formula(r, c, r + height - 1, c + width - 1, Formula::new(spill.formula))
                .unwrap();
        }
    }
    wb.save(path).unwrap();
}

/// The first sheet of the file after LibreOffice recalculated it.
fn libreoffice_sheet(soffice: &Path, input: &Path, dir: &Path) -> calamine::Range<calamine::Data> {
    let user = dir.join("profile/user");
    std::fs::create_dir_all(&user).unwrap();
    std::fs::write(user.join("registrymodifications.xcu"), RECALC_PROFILE).unwrap();
    let out = dir.join("out");
    let profile = dir.join("profile").to_string_lossy().replace('\\', "/");
    let profile = if profile.starts_with('/') {
        format!("file://{profile}")
    } else {
        format!("file:///{profile}")
    };
    Command::new(soffice)
        .arg(format!("-env:UserInstallation={profile}"))
        .args([
            "--headless",
            "--norestore",
            "--convert-to",
            "xlsx:Calc MS Excel 2007 XML",
            "--outdir",
        ])
        .arg(&out)
        .arg(input)
        .output()
        .unwrap();
    let mut wb = open_workbook_auto(out.join(input.file_name().unwrap())).unwrap();
    wb.worksheet_range_at(0).unwrap().unwrap()
}

/// The value at (row, col), both from 1, in a sheet read by calamine.
fn sheet_value(range: &calamine::Range<calamine::Data>, row: u32, col: u32) -> CellValue {
    match range.get_value((row - 1, col - 1)) {
        None | Some(calamine::Data::Empty) => CellValue::Empty,
        Some(calamine::Data::Int(i)) => CellValue::Number(*i as f64),
        Some(calamine::Data::Float(f)) => CellValue::Number(*f),
        Some(calamine::Data::Bool(b)) => CellValue::Bool(*b),
        Some(calamine::Data::String(s)) => CellValue::Text(s.clone()),
        Some(calamine::Data::DateTime(dt)) => CellValue::Number(dt.as_f64()),
        Some(calamine::Data::Error(e)) => {
            CellValue::Error(ErrorKind::from_code(&e.to_string()).unwrap_or(ErrorKind::Error))
        }
        Some(other) => CellValue::Text(other.to_string()),
    }
}

fn same(a: &CellValue, b: &CellValue) -> bool {
    match (a, b) {
        (CellValue::Number(x), CellValue::Number(y)) => (x - y).abs() <= 1e-9 * y.abs().max(1.0),
        _ => a == b,
    }
}

#[test]
fn functions_match_libreoffice() {
    let cases: Vec<_> = groups()
        .into_iter()
        .flat_map(|(g, cs)| cs.iter().map(move |c| (g, c)))
        .collect();
    let formulas: Vec<&str> = cases.iter().map(|(_, c)| c.formula).collect();
    let dir = std::env::temp_dir().join(format!("bubu-fn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("functions.xlsx");
    write_book(&path, &formulas, false);

    let mut engine = Engine::open_xlsx(&path).unwrap();
    engine.recalculate();
    let engine_values: Vec<CellValue> = (0..cases.len())
        .map(|i| {
            engine
                .value(CellAddr::new(0, i as u32 + 1, FORMULA_COLUMN))
                .unwrap()
        })
        .collect();

    let Some(soffice) = soffice() else {
        std::fs::remove_dir_all(&dir).ok();
        eprintln!("LibreOffice not installed: skipped");
        return;
    };
    let sheet = libreoffice_sheet(&soffice, &path, &dir);
    let lo: Vec<CellValue> = (0..cases.len())
        .map(|i| sheet_value(&sheet, i as u32 + 1, FORMULA_COLUMN))
        .collect();
    std::fs::remove_dir_all(&dir).ok();

    let table = std::env::var("BUBU_FN_TABLE").is_ok();
    let mut wrong = Vec::new();
    for (i, (group, case)) in cases.iter().enumerate() {
        let (e, l) = (&engine_values[i], &lo[i]);
        if table {
            println!(
                "{group}\t{}\t{}\t{}\t{}",
                case.formula,
                case.excel,
                shown(e),
                shown(l)
            );
        }
        if case.same_in_libreoffice && !same(e, l) {
            let excel = if matches(case.excel, e) {
                "engine = Excel"
            } else {
                "engine ≠ Excel"
            };
            wrong.push(format!(
                "[{group}] {}: engine {}, LibreOffice {} ({excel})",
                case.formula,
                shown(e),
                shown(l)
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} cases differ from LibreOffice:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Every spilled cell matches LibreOffice, and spills no further.
#[test]
fn spills_match_libreoffice() {
    let engine = evaluate_spills();
    let Some(soffice) = soffice() else {
        eprintln!("LibreOffice not installed: skipped");
        return;
    };
    let dir = std::env::temp_dir().join(format!("bubu-spill-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("spills.xlsx");
    write_book(&path, &[], true);
    let sheet = libreoffice_sheet(&soffice, &path, &dir);
    std::fs::remove_dir_all(&dir).ok();

    let mut wrong = Vec::new();
    for (i, spill) in SPILLS.iter().enumerate() {
        for (row, col, _) in spill_cells(i) {
            let e = engine.value(CellAddr::new(0, row, col)).unwrap();
            let l = sheet_value(&sheet, row, col);
            if !same(&e, &l) {
                wrong.push(format!(
                    "{} at R{row}C{col}: engine {}, LibreOffice {}",
                    spill.formula,
                    shown(&e),
                    shown(&l)
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} spilled cells differ from LibreOffice:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
