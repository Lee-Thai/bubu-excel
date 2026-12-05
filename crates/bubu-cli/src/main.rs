//! bubu-cli: developer tool.
//!
//! Security: by default only prints summary numbers and cell addresses (sheets by index),
//! never cell values, sheet names or formulas. Add --show-values to see details
//! (only when the user runs it themselves; see the "Bảo mật dữ liệu" section of CLAUDE.md).

// Keep every dependency listed in docs/architecture.md (bubu-cli uses all crates).
use bubu_format as _;
use bubu_functions as _;
use bubu_xlsx as _;

mod cached;
mod diff;
mod formulas;
mod inspect;
mod libreoffice;
mod pdf;
mod recalc;
mod report;
mod roundtrip;
mod rules;
mod tempdir;

use std::path::PathBuf;
use std::process::ExitCode;

/// Options shared by all commands.
pub struct Options {
    pub file: PathBuf,
    pub show_values: bool,
    pub limit: usize,
}

const USAGE: &str = "Cách dùng:
  bubu-cli inspect <file.xlsx> [--show-values] [--limit N]
      Mở bằng engine, tính lại, so với giá trị Excel đã lưu trong file.
  bubu-cli compare <file.xlsx> [--show-values] [--limit N]
      Mở bằng engine và bằng LibreOffice (tính lại), so từng ô.
  bubu-cli recalc <file.xlsx> [--limit N]
      Sửa thử vài ô số, đo tính lại tăng dần và so với tính lại toàn bộ.
  bubu-cli roundtrip <file.xlsx> [--limit N]
      Lưu bằng engine rồi mở lại; so giá trị, công thức, định dạng, bố cục, thành phần xlsx.
  bubu-cli pdf <file.xlsx|file.xls>
      Chia trang để in từng sheet và tạo PDF trong bộ nhớ; chỉ in số trang và thiết lập.

  --show-values  in tên sheet và giá trị ô (mặc định ẩn để bảo mật)
  --limit N      số ô lệch tối đa được liệt kê (mặc định 30)
  Biến môi trường BUBU_SOFFICE: đường dẫn soffice nếu không tự tìm được.";

fn parse(args: &[String]) -> Result<(String, Options), String> {
    let mut cmd = None;
    let mut file = None;
    let mut show_values = false;
    let mut limit = 30;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--show-values" => show_values = true,
            "--limit" => {
                let n = it.next().ok_or("thiếu số sau --limit")?;
                limit = n.parse().map_err(|_| format!("--limit không hợp lệ: {n}"))?;
            }
            "-h" | "--help" => return Err(String::new()),
            s if s.starts_with("--") => return Err(format!("tuỳ chọn lạ: {s}")),
            s if cmd.is_none() => cmd = Some(s.to_string()),
            s if file.is_none() => file = Some(PathBuf::from(s)),
            s => return Err(format!("thừa tham số: {s}")),
        }
    }
    let cmd = cmd.ok_or("thiếu lệnh")?;
    let file = file.ok_or("thiếu đường dẫn file")?;
    Ok((
        cmd,
        Options {
            file,
            show_values,
            limit,
        },
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, opts) = match parse(&args) {
        Ok(v) => v,
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("Lỗi: {msg}\n");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let result = match cmd.as_str() {
        "inspect" => inspect::run(&opts),
        "compare" => libreoffice::run_compare(&opts),
        "recalc" => recalc::run(&opts),
        "roundtrip" => roundtrip::run(&opts),
        "pdf" => pdf::run(&opts),
        other => Err(format!("lệnh lạ: {other}\n\n{USAGE}")),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(msg) => {
            eprintln!("Lỗi: {msg}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn parses_args() {
        let (cmd, o) = parse(&s(&["compare", "a.xlsx", "--limit", "5"])).unwrap();
        assert_eq!(cmd, "compare");
        assert_eq!(o.file, PathBuf::from("a.xlsx"));
        assert_eq!(o.limit, 5);
        assert!(!o.show_values);
        assert!(parse(&s(&["compare"])).is_err());
        assert!(parse(&s(&["compare", "a", "--x"])).is_err());
    }
}
