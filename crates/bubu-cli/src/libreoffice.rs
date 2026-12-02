//! `bubu-cli compare`: lets LibreOffice open and recalculate the file, then compares with the engine.

use std::path::{Path, PathBuf};
use std::process::Command;

use bubu_engine::Engine;

use crate::tempdir::TempDir;
use crate::{cached, diff, report, Options};

/// Forces LibreOffice to recalculate formulas when opening xlsx (by default it uses the saved values).
const RECALC_PROFILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<item oor:path="/org.openoffice.Office.Calc/Formula/Load"><prop oor:name="OOXMLRecalcMode" oor:op="fuse"><value>0</value></prop></item>
<item oor:path="/org.openoffice.Office.Calc/Formula/Load"><prop oor:name="ODFRecalcMode" oor:op="fuse"><value>0</value></prop></item>
</oor:items>
"#;

pub fn find_soffice() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("BUBU_SOFFICE") {
        return Some(PathBuf::from(p));
    }
    let candidates = [
        "/Applications/LibreOffice.app/Contents/MacOS/soffice",
        r"C:\Program Files\LibreOffice\program\soffice.exe",
        r"C:\Program Files (x86)\LibreOffice\program\soffice.exe",
        "/usr/bin/soffice",
        "/usr/bin/libreoffice",
    ];
    candidates.iter().map(PathBuf::from).find(|p| p.exists())
}

/// A file:/// URL for -env:UserInstallation (Windows needs "/" separators).
fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

/// Has LibreOffice recalculate `input` and save it as xlsx in `out`. Returns the output path.
fn recalc_with_libreoffice(soffice: &Path, input: &Path, out: &TempDir) -> Result<PathBuf, String> {
    let profile = out.path().join("profile");
    let user = profile.join("user");
    std::fs::create_dir_all(&user).map_err(|e| e.to_string())?;
    std::fs::write(user.join("registrymodifications.xcu"), RECALC_PROFILE).map_err(|e| e.to_string())?;
    let outdir = out.path().join("out");
    std::fs::create_dir_all(&outdir).map_err(|e| e.to_string())?;
    // Vietnamese diacritics in the file name make LibreOffice save to the wrong place (NFC/NFD on macOS),
    // so copy the file to an ASCII name in the temp directory.
    let source = out.path().join("input.xlsx");
    std::fs::copy(input, &source).map_err(|e| format!("không chép được file: {e}"))?;

    let status = Command::new(soffice)
        .arg(format!("-env:UserInstallation={}", file_url(&profile)))
        .args([
            "--headless",
            "--norestore",
            "--convert-to",
            "xlsx:Calc MS Excel 2007 XML",
            "--outdir",
        ])
        .arg(&outdir)
        .arg(&source)
        .output()
        .map_err(|e| format!("không chạy được LibreOffice: {e}"))?;
    let result = outdir.join("input.xlsx");
    if !result.exists() {
        return Err(format!(
            "LibreOffice không tạo được file (mã thoát {:?})",
            status.status.code()
        ));
    }
    Ok(result)
}

pub fn run_compare(opts: &Options) -> Result<bool, String> {
    let soffice =
        find_soffice().ok_or("không tìm thấy LibreOffice; cài LibreOffice hoặc đặt BUBU_SOFFICE")?;
    let mut engine = Engine::open_xlsx(&opts.file).map_err(|e| e.to_string())?;
    engine.recalculate();
    let snap = diff::snapshot(&engine)?;

    // Intermediate files hold real data: they live in the temp dir, deleted when `tmp` is dropped.
    let tmp = TempDir::new("bubu-compare").map_err(|e| e.to_string())?;
    let lo_file = recalc_with_libreoffice(&soffice, &opts.file, &tmp)?;
    let lo = cached::read(&lo_file)?;
    drop(tmp);

    if lo.sheet_names.len() != engine.sheet_count() {
        println!(
            "Cảnh báo: số sheet khác nhau (LibreOffice {}, engine {})",
            lo.sheet_names.len(),
            engine.sheet_count()
        );
    }
    println!(
        "Số ô có giá trị: engine {}, LibreOffice {}",
        snap.values.len(),
        lo.values.len()
    );
    let diffs = diff::compare(&snap.values, &lo.values);

    // LibreOffice does not always agree with Excel. Cells where the engine matches the value
    // Excel saved in the file are reported separately, not counted as engine errors.
    let excel = cached::read(&opts.file)?;
    let empty = bubu_model::CellValue::Empty;
    let (lo_only, real): (Vec<_>, Vec<_>) = diffs
        .into_iter()
        .partition(|d| diff::same(&d.left, excel.values.get(&d.addr).unwrap_or(&empty)));
    let names = engine.sheet_names();
    let functions_of = |a| diff::functions_in(&engine, a);
    report::print_diffs(
        &real,
        &snap.formula_cells,
        &functions_of,
        &names,
        "engine",
        "LibreOffice",
        opts,
    );
    if !lo_only.is_empty() {
        println!();
        println!("Lệch nhưng engine khớp giá trị Excel lưu sẵn (LibreOffice tính khác Excel):");
        report::print_diffs(
            &lo_only,
            &snap.formula_cells,
            &functions_of,
            &names,
            "engine",
            "LibreOffice",
            opts,
        );
    }
    Ok(real.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls() {
        assert_eq!(file_url(Path::new("/tmp/a b")), "file:///tmp/a b");
        assert_eq!(file_url(Path::new(r"C:\Temp\x")), "file:///C:/Temp/x");
    }
}
