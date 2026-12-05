//! Sheet geometry in points, as printed: column widths and row heights,
//! hidden rows and columns, merged areas, and the range that has content.

use std::collections::HashMap;

use bubu_engine::{Engine, DEFAULT_ROW_HEIGHT};
use bubu_model::{CellRange, CellValue};

use crate::{ExportError, Result};

/// Maximum digit width of Calibri 11 at 96 dpi: Excel's unit for column widths.
const DIGIT_PX: f64 = 7.0;
/// Excel's column width in pixels when the file gives none (8.43 characters).
const DEFAULT_COL_PX: f64 = 64.0;
const PX_TO_PT: f64 = 72.0 / 96.0;

/// Sheet defaults stored in the file (bubu-xlsx reads them), xlsx units.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetDefaults {
    /// Default column width in characters as in `<col width>`.
    pub col_width: Option<f64>,
    /// Default row height in points.
    pub row_height: Option<f64>,
}

/// Column width as stored in xlsx -> pixels (ECMA-376 18.3.1.13).
fn col_px(width: f64) -> f64 {
    (((256.0 * width + (128.0 / DIGIT_PX).trunc()) / 256.0) * DIGIT_PX).trunc()
}

#[derive(Debug, Clone, Default)]
pub struct Grid {
    pub sheet: u32,
    default_width: f64,
    default_height: f64,
    widths: HashMap<u32, f64>,
    heights: HashMap<u32, f64>,
    pub merged: Vec<CellRange>,
}

impl Grid {
    pub fn new(engine: &Engine, sheet: u32, defaults: SheetDefaults) -> Result<Self> {
        let layout = engine.sheet_layout(sheet).map_err(ExportError::engine)?;
        let mut widths = HashMap::new();
        for c in &layout.columns {
            let w = if c.hidden { 0.0 } else { col_px(c.size) * PX_TO_PT };
            // Column runs may cover the whole sheet; only the first columns can matter.
            for col in c.first..=c.last.min(c.first + 16_384) {
                widths.insert(col, w);
            }
        }
        let heights = layout
            .rows
            .iter()
            .map(|r| (r.first, if r.hidden { 0.0 } else { r.size }))
            .collect();
        Ok(Self {
            sheet,
            default_width: defaults.col_width.map(col_px).unwrap_or(DEFAULT_COL_PX) * PX_TO_PT,
            default_height: (defaults.row_height.unwrap_or(DEFAULT_ROW_HEIGHT) * 96.0 / 72.0).round()
                * PX_TO_PT,
            widths,
            heights,
            merged: layout.merged,
        })
    }

    /// Width in points, 0 for a hidden column.
    pub fn col_width(&self, col: u32) -> f64 {
        self.widths.get(&col).copied().unwrap_or(self.default_width)
    }

    /// Height in points, 0 for a hidden row.
    pub fn row_height(&self, row: u32) -> f64 {
        self.heights
            .get(&row)
            .map(|h| (h * 96.0 / 72.0).round() * PX_TO_PT)
            .unwrap_or(self.default_height)
    }
}

/// Rows and columns holding something to print: values, or merged areas.
/// None for an empty sheet.
pub fn used_range(engine: &Engine, sheet: u32) -> Option<CellRange> {
    let mut range: Option<CellRange> = None;
    let mut grow = |r1: u32, c1: u32, r2: u32, c2: u32| {
        range = Some(match range {
            None => CellRange::new(sheet, r1, c1, r2, c2),
            Some(r) => CellRange::new(
                sheet,
                r.first_row.min(r1),
                r.first_col.min(c1),
                r.last_row.max(r2),
                r.last_col.max(c2),
            ),
        });
    };
    for a in engine.cells().into_iter().filter(|a| a.sheet == sheet) {
        // Like Excel: a fill or a border prints, a font or number format alone does not.
        let shows = !matches!(engine.value(a), Ok(CellValue::Empty) | Err(_))
            || engine.cell_style(a).is_ok_and(|s| {
                let b = &s.borders;
                s.fill.is_some()
                    || b.left.is_some()
                    || b.right.is_some()
                    || b.top.is_some()
                    || b.bottom.is_some()
            });
        if shows {
            grow(a.row, a.col, a.row, a.col);
        }
    }
    if let Ok(layout) = engine.sheet_layout(sheet) {
        for m in layout.merged {
            grow(m.first_row, m.first_col, m.last_row, m.last_col);
        }
    }
    range
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excel_column_widths() {
        assert_eq!(col_px(9.140625), 64.0);
        assert_eq!(col_px(13.7109375), 96.0);
    }
}
