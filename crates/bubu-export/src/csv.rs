//! CSV UTF-8 like Excel's "CSV UTF-8 (Comma delimited)": one sheet, text as
//! displayed, a byte order mark so Excel reads the Vietnamese letters, CRLF.
//! Hidden columns are left out (Excel keeps them), so the file holds what is
//! seen on screen.

use bubu_engine::{Engine, FILL_MARK};
use bubu_model::{CellAddr, CellValue};

use crate::{ExportError, Result};

const BOM: &str = "\u{feff}";

/// The sheet from A1 to its last cell with a value, without hidden columns.
pub fn csv(engine: &Engine, sheet: u32) -> Result<Vec<u8>> {
    let layout = engine.sheet_layout(sheet).map_err(ExportError::engine)?;
    let hidden = |col: u32| {
        layout
            .columns
            .iter()
            .any(|c| c.hidden && c.first <= col && col <= c.last)
    };
    let used: Vec<CellAddr> = engine
        .cells()
        .into_iter()
        .filter(|a| a.sheet == sheet)
        .filter(|a| !matches!(engine.value(*a), Ok(CellValue::Empty) | Err(_)))
        .collect();
    let last_row = used.iter().map(|a| a.row).max().unwrap_or(0);
    let last_col = used.iter().map(|a| a.col).max().unwrap_or(0);
    let cols: Vec<u32> = (1..=last_col).filter(|&c| !hidden(c)).collect();
    let mut out = String::from(BOM);
    for row in 1..=last_row {
        let fields = cols
            .iter()
            .map(|&col| {
                let addr = CellAddr::new(sheet, row, col);
                let text = engine.cell_display(addr).map_err(ExportError::engine)?.text;
                Ok(field(text.replace(FILL_MARK, "").trim()))
            })
            .collect::<Result<Vec<_>>>()?;
        out.push_str(&fields.join(","));
        out.push_str("\r\n");
    }
    Ok(out.into_bytes())
}

/// Quotes a field holding a comma, a quote or a line break.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_displayed_text_with_bom() {
        let mut e = Engine::new_empty().unwrap();
        e.set_input(CellAddr::new(0, 1, 1), "Diễn giải").unwrap();
        e.set_input(CellAddr::new(0, 1, 3), "Số tiền").unwrap();
        e.set_input(CellAddr::new(0, 2, 1), "Mua \"bút\", giấy").unwrap();
        e.set_input(CellAddr::new(0, 2, 3), "1500000").unwrap();
        let patch = bubu_model::StylePatch {
            num_fmt: Some("#,##0".into()),
            ..Default::default()
        };
        e.apply_style(&[bubu_model::CellRange::new(0, 2, 3, 2, 3)], &patch)
            .unwrap();
        e.recalculate();
        let text = String::from_utf8(csv(&e, 0).unwrap()).unwrap();
        assert_eq!(
            text,
            "\u{feff}Diễn giải,,Số tiền\r\n\"Mua \"\"bút\"\", giấy\",,\"1,500,000\"\r\n"
        );
    }
}

#[cfg(test)]
mod hidden_tests {
    use super::*;
    use bubu_engine::Axis;

    #[test]
    fn leaves_out_hidden_columns() {
        let mut e = Engine::new_empty().unwrap();
        for (col, text) in [(1, "Mã"), (2, "Lịch (bản sao)"), (3, "Lịch")] {
            e.set_input(CellAddr::new(0, 1, col), text).unwrap();
            e.set_input(CellAddr::new(0, 2, col), &format!("{col}0")).unwrap();
        }
        e.set_hidden(0, Axis::Columns, 2, 2, true).unwrap();
        e.recalculate();
        let text = String::from_utf8(csv(&e, 0).unwrap()).unwrap();
        assert_eq!(text, "\u{feff}Mã,Lịch\r\n10,30\r\n");
    }
}
