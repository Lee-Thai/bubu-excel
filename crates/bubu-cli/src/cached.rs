//! Reads the values saved in the file (computed by Excel or LibreOffice) with calamine.

use std::collections::BTreeMap;
use std::path::Path;

use bubu_model::{CellAddr, CellValue, ErrorKind};
use calamine::{open_workbook_auto, Data, Reader};

pub type Values = BTreeMap<CellAddr, CellValue>;

pub struct Cached {
    pub sheet_names: Vec<String>,
    pub values: Values,
}

pub fn read(path: &Path) -> Result<Cached, String> {
    let mut wb = open_workbook_auto(path).map_err(|e| format!("calamine không mở được file: {e}"))?;
    let sheet_names = wb.sheet_names().to_vec();
    let mut values = Values::new();
    for i in 0..sheet_names.len() {
        let Some(range) = wb.worksheet_range_at(i) else {
            continue;
        };
        let range = range.map_err(|e| format!("calamine không đọc được sheet {}: {e}", i + 1))?;
        let Some((r0, c0)) = range.start() else { continue };
        for (r, c, d) in range.used_cells() {
            let v = convert(d);
            if v != CellValue::Empty {
                let addr = CellAddr::new(i as u32, r0 + r as u32 + 1, c0 + c as u32 + 1);
                values.insert(addr, v);
            }
        }
    }
    Ok(Cached { sheet_names, values })
}

fn convert(d: &Data) -> CellValue {
    match d {
        Data::Empty => CellValue::Empty,
        Data::Int(i) => CellValue::Number(*i as f64),
        Data::Float(f) => CellValue::Number(*f),
        Data::Bool(b) => CellValue::Bool(*b),
        Data::String(s) if s.is_empty() => CellValue::Empty,
        Data::String(s) => CellValue::Text(s.clone()),
        Data::DateTime(dt) => CellValue::Number(dt.as_f64()),
        Data::DateTimeIso(s) | Data::DurationIso(s) => CellValue::Text(s.clone()),
        Data::Error(e) => CellValue::Error(ErrorKind::from_code(&e.to_string()).unwrap_or(ErrorKind::Error)),
    }
}
