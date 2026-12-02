//! `bubu-cli compare`: để LibreOffice mở và tính lại file, rồi so với engine.

use std::path::{Path, PathBuf};
use std::process::Command;

use bubu_engine::Engine;

use crate::tempdir::TempDir;
use crate::{cached, diff, report, Options};

/// Ép LibreOffice luôn tính lại công thức khi mở file xlsx (mặc định nó dùng giá trị lưu sẵn).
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

/// Đường dẫn dạng file:/// cho -env:UserInstallation (Windows cần dấu "/").
fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

/// Cho LibreOffice tính lại `input` và lưu ra xlsx trong `out`. Trả về đường dẫn file kết quả.
fn recalc_with_libreoffice(soffice: &Path, input: &Path, out: &TempDir) -> Result<PathBuf, String> {
    let profile = out.path().join("profile");
    let user = profile.join("user");
    std::fs::create_dir_all(&user).map_err(|e| e.to_string())?;
    std::fs::write(user.join("registrymodifications.xcu"), RECALC_PROFILE).map_err(|e| e.to_string())?;
    let outdir = out.path().join("out");
    std::fs::create_dir_all(&outdir).map_err(|e| e.to_string())?;
    // Tên file có dấu tiếng Việt làm LibreOffice lưu sai chỗ (NFC/NFD trên macOS),
    // nên chép sang tên ASCII trong thư mục tạm.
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

    // File trung gian chứa dữ liệu thật: nằm trong thư mục tạm, xoá khi `tmp` bị drop.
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

    // LibreOffice không phải lúc nào cũng giống Excel. Ô nào engine khớp giá trị Excel
    // lưu sẵn trong file thì tách riêng, không tính là lỗi của engine.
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
