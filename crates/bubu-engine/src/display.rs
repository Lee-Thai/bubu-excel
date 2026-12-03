//! What a cell shows: the formatted text and the colour picked by the number
//! format (e.g. `[Red]`). Where the format repeats a character to fill the
//! cell (`*` in accounting formats) the text holds `FILL_MARK`, so the grid
//! can push the parts to the left and right edges like Excel.

use bubu_model::CellAddr;
use ironcalc::base::formatter::format::format_number;
use ironcalc::base::locale::get_locale;

use crate::{Engine, EngineError, Result, LOCALE};

/// Marks where an accounting format fills the cell with spaces.
pub const FILL_MARK: char = '\u{1}';

#[derive(Debug, Clone, PartialEq)]
pub struct CellDisplay {
    pub text: String,
    /// "#RRGGBB" from the number format, if it sets a colour.
    pub color: Option<String>,
}

/// Colours a number format can name, in IronCalc's index order.
const FORMAT_COLORS: [&str; 7] = [
    "#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF",
];

/// Replaces `*X` (repeat X to fill) with a quoted fill marker, leaving quoted
/// text and escaped characters alone.
fn mark_fill(format: &str) -> String {
    let mut out = String::with_capacity(format.len() + 4);
    let mut chars = format.chars();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                quoted = !quoted;
                out.push(c);
            }
            '\\' | '_' if !quoted => {
                out.push(c);
                if let Some(n) = chars.next() {
                    out.push(n);
                }
            }
            '*' if !quoted => {
                // An escaped character, not a quoted one: `"\u{1}""-"` would read as one
                // quoted string with an escaped quote inside.
                chars.next();
                out.push('\\');
                out.push(FILL_MARK);
            }
            _ => out.push(c),
        }
    }
    out
}

/// Formats `n` with number format `num_fmt` (e.g. for a preview).
pub fn format_display(n: f64, num_fmt: &str) -> Result<CellDisplay> {
    let locale = get_locale(LOCALE).map_err(EngineError::Engine)?;
    let f = format_number(n, &mark_fill(num_fmt), locale);
    let color = f
        .color
        .and_then(|i| FORMAT_COLORS.get(i as usize))
        .map(|c| c.to_string());
    Ok(CellDisplay { text: f.text, color })
}

impl Engine {
    pub fn cell_display(&self, addr: CellAddr) -> Result<CellDisplay> {
        let (sheet, row, col) = (addr.sheet, addr.row as i32, addr.col as i32);
        let value = self
            .model()
            .get_cell_value_by_index(sheet, row, col)
            .map_err(EngineError::Engine)?;
        let ironcalc::base::cell::CellValue::Number(n) = value else {
            return Ok(CellDisplay {
                text: self.display_text(addr)?,
                color: None,
            });
        };
        let num_fmt = self
            .model()
            .get_style_for_cell(sheet, row, col)
            .map_err(EngineError::Engine)?
            .num_fmt;
        format_display(n, &num_fmt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_fill_outside_quotes() {
        assert_eq!(mark_fill("_(* #,##0_)"), "_(\\\u{1}#,##0_)");
        assert_eq!(mark_fill("\"*\"0"), "\"*\"0");
        assert_eq!(mark_fill("0\\*"), "0\\*");
    }
}
