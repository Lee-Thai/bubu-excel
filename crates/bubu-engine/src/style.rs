//! Cell formatting: converts between IronCalc's styles and bubu-model's
//! `CellStyle`, and applies `StylePatch` changes to ranges.

use bubu_model::{
    BorderLine, Borders, CellAddr, CellRange, CellStyle, HAlign, LineStyle, StylePatch, VAlign,
};
use ironcalc::base::types::{
    Alignment, BorderItem, BorderStyle, Color, HorizontalAlignment, Style, VerticalAlignment,
};

use crate::{Engine, EngineError, Result};

/// Most cells a single formatting change may touch (whole columns are limited
/// to the rows actually in use, so this is only hit by huge explicit ranges).
const MAX_STYLED_CELLS: u64 = 2_000_000;
/// More whole rows/columns than this at once (a whole-sheet selection) only format the cells.
const MAX_STYLED_LINES: u32 = 100_000;
pub(crate) const LAST_ROW: u32 = 1_048_576;
pub(crate) const LAST_COL: u32 = 16_384;

fn h_from(a: &HorizontalAlignment) -> HAlign {
    match a {
        HorizontalAlignment::General => HAlign::General,
        HorizontalAlignment::Left => HAlign::Left,
        HorizontalAlignment::Center => HAlign::Center,
        HorizontalAlignment::Right => HAlign::Right,
        HorizontalAlignment::Fill => HAlign::Fill,
        HorizontalAlignment::Justify => HAlign::Justify,
        HorizontalAlignment::CenterContinuous => HAlign::CenterContinuous,
        HorizontalAlignment::Distributed => HAlign::Distributed,
    }
}

fn h_to(a: HAlign) -> HorizontalAlignment {
    match a {
        HAlign::General => HorizontalAlignment::General,
        HAlign::Left => HorizontalAlignment::Left,
        HAlign::Center => HorizontalAlignment::Center,
        HAlign::Right => HorizontalAlignment::Right,
        HAlign::Fill => HorizontalAlignment::Fill,
        HAlign::Justify => HorizontalAlignment::Justify,
        HAlign::CenterContinuous => HorizontalAlignment::CenterContinuous,
        HAlign::Distributed => HorizontalAlignment::Distributed,
    }
}

fn v_from(a: &VerticalAlignment) -> VAlign {
    match a {
        VerticalAlignment::Top => VAlign::Top,
        VerticalAlignment::Center => VAlign::Center,
        VerticalAlignment::Bottom => VAlign::Bottom,
        VerticalAlignment::Justify => VAlign::Justify,
        VerticalAlignment::Distributed => VAlign::Distributed,
    }
}

fn v_to(a: VAlign) -> VerticalAlignment {
    match a {
        VAlign::Top => VerticalAlignment::Top,
        VAlign::Center => VerticalAlignment::Center,
        VAlign::Bottom => VerticalAlignment::Bottom,
        VAlign::Justify => VerticalAlignment::Justify,
        VAlign::Distributed => VerticalAlignment::Distributed,
    }
}

fn line_from(s: &BorderStyle) -> LineStyle {
    match s {
        BorderStyle::Thin => LineStyle::Thin,
        BorderStyle::Medium => LineStyle::Medium,
        BorderStyle::Thick => LineStyle::Thick,
        BorderStyle::Double => LineStyle::Double,
        BorderStyle::Dotted => LineStyle::Dotted,
        BorderStyle::Hair => LineStyle::Hair,
        BorderStyle::Dashed => LineStyle::Dashed,
        BorderStyle::MediumDashed => LineStyle::MediumDashed,
        BorderStyle::DashDot => LineStyle::DashDot,
        BorderStyle::MediumDashDot => LineStyle::MediumDashDot,
        BorderStyle::DashDotDot => LineStyle::DashDotDot,
        BorderStyle::MediumDashDotDot => LineStyle::MediumDashDotDot,
        BorderStyle::SlantDashDot => LineStyle::SlantDashDot,
    }
}

pub(crate) fn line_to(s: LineStyle) -> BorderStyle {
    match s {
        LineStyle::Thin => BorderStyle::Thin,
        LineStyle::Medium => BorderStyle::Medium,
        LineStyle::Thick => BorderStyle::Thick,
        LineStyle::Double => BorderStyle::Double,
        LineStyle::Dotted => BorderStyle::Dotted,
        LineStyle::Hair => BorderStyle::Hair,
        LineStyle::Dashed => BorderStyle::Dashed,
        LineStyle::MediumDashed => BorderStyle::MediumDashed,
        LineStyle::DashDot => BorderStyle::DashDot,
        LineStyle::MediumDashDot => BorderStyle::MediumDashDot,
        LineStyle::DashDotDot => BorderStyle::DashDotDot,
        LineStyle::MediumDashDotDot => BorderStyle::MediumDashDotDot,
        LineStyle::SlantDashDot => BorderStyle::SlantDashDot,
    }
}

/// "#RRGGBB" (or "RRGGBB") to an IronCalc colour; anything else means no colour.
pub(crate) fn color_to(c: &Option<String>) -> Color {
    match c {
        Some(hex) => {
            let hex = if hex.starts_with('#') {
                hex.to_uppercase()
            } else {
                format!("#{}", hex.to_uppercase())
            };
            Color::from_rgb(&hex).unwrap_or(Color::None)
        }
        None => Color::None,
    }
}

fn border_to(b: &Option<BorderLine>) -> Option<BorderItem> {
    b.as_ref().map(|l| BorderItem {
        style: line_to(l.style),
        color: color_to(&l.color),
    })
}

impl Engine {
    /// Puts the border line styles of the file's styles.xml (by border index:
    /// left, right, top, bottom) over those IronCalc read, which reads Excel's
    /// camelCase names and the styles it does not know as thin. Only for a
    /// workbook just opened, before any edit.
    pub fn load_border_styles(&mut self, borders: &[[Option<LineStyle>; 4]]) {
        let list = &mut self.model_mut().workbook.styles.borders;
        for (b, sides) in list.iter_mut().zip(borders) {
            for (item, style) in [&mut b.left, &mut b.right, &mut b.top, &mut b.bottom]
                .into_iter()
                .zip(sides)
            {
                if let (Some(item), Some(style)) = (item.as_mut(), style) {
                    item.style = line_to(*style);
                }
            }
        }
    }

    pub(crate) fn rgb(&self, c: &Color) -> Option<String> {
        let s = c.to_rgb(&self.model().workbook.theme);
        (!s.is_empty()).then(|| s.to_uppercase())
    }

    fn border_from(&self, b: &Option<BorderItem>) -> Option<BorderLine> {
        b.as_ref().map(|i| BorderLine {
            style: line_from(&i.style),
            color: self.rgb(&i.color),
        })
    }

    /// The formatting of a cell (from the cell, its row or its column).
    pub fn cell_style(&self, addr: CellAddr) -> Result<CellStyle> {
        let s = self
            .model()
            .get_style_for_cell(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)?;
        Ok(self.style_view(&s))
    }

    /// An IronCalc style as a `CellStyle`, colours resolved.
    pub(crate) fn style_view(&self, s: &Style) -> CellStyle {
        let align = s.alignment.clone().unwrap_or_default();
        CellStyle {
            font_name: s.font.name.clone(),
            font_size: s.font.sz as f64,
            bold: s.font.b,
            italic: s.font.i,
            underline: s.font.u,
            strike: s.font.strike,
            color: self.rgb(&s.font.color),
            fill: self.rgb(&s.fill.color),
            h_align: h_from(&align.horizontal),
            v_align: v_from(&align.vertical),
            wrap: align.wrap_text,
            num_fmt: s.num_fmt.clone(),
            borders: Borders {
                left: self.border_from(&s.border.left),
                right: self.border_from(&s.border.right),
                top: self.border_from(&s.border.top),
                bottom: self.border_from(&s.border.bottom),
            },
        }
    }

    /// Applies `patch` to every cell of the ranges. Whole rows/columns only
    /// touch the part of the sheet in use.
    pub fn apply_style(&mut self, ranges: &[CellRange], patch: &StylePatch) -> Result<()> {
        let mut styled = Vec::new();
        for range in ranges {
            // Whole rows/columns only cover the part of the sheet in use.
            let (max_row, max_col) = self.used_extent(range.sheet)?;
            let last_row = if range.last_row >= LAST_ROW {
                max_row.max(range.first_row)
            } else {
                range.last_row
            };
            let last_col = if range.last_col >= LAST_COL {
                max_col.max(range.first_col)
            } else {
                range.last_col
            };
            let cells = (last_row - range.first_row + 1) as u64 * (last_col - range.first_col + 1) as u64;
            if cells > MAX_STYLED_CELLS {
                return Err(EngineError::Engine(format!(
                    "vùng quá lớn để định dạng ({cells} ô)"
                )));
            }
            for row in range.first_row..=last_row {
                for col in range.first_col..=last_col {
                    let (r, c) = (row as i32, col as i32);
                    styled.push((range.sheet, r, c, self.patched(range.sheet, r, c, patch)?));
                }
            }
        }
        self.grouped(|e| {
            e.user.set_cells_style(&styled).map_err(EngineError::Engine)?;
            for range in ranges {
                // Whole rows (or columns) also keep the format for cells filled later.
                if range.first_col == 1 && range.last_col >= LAST_COL && range.last_row < LAST_ROW {
                    e.style_lines(range, true, patch)?;
                } else if range.first_row == 1 && range.last_row >= LAST_ROW && range.last_col < LAST_COL {
                    e.style_lines(range, false, patch)?;
                }
            }
            Ok(())
        })
    }

    /// Last row and column holding a cell in `sheet` (at least 1).
    pub(crate) fn used_extent(&self, sheet: u32) -> Result<(u32, u32)> {
        let ws = self
            .model()
            .workbook
            .worksheet(sheet)
            .map_err(EngineError::Engine)?;
        let mut max = (1u32, 1u32);
        for (row, col, _) in ws.sheet_data.cells() {
            max = (max.0.max(row as u32), max.1.max(col as u32));
        }
        Ok(max)
    }

    /// The cell's style with `p` applied.
    fn patched(&self, sheet: u32, row: i32, col: i32, p: &StylePatch) -> Result<Style> {
        let s: Style = self
            .model()
            .get_style_for_cell(sheet, row, col)
            .map_err(EngineError::Engine)?;
        Ok(patch_style(s, p))
    }

    /// Formats whole rows (or columns) themselves, so cells filled there later get `patch`.
    fn style_lines(&mut self, range: &CellRange, rows: bool, patch: &StylePatch) -> Result<()> {
        let (first, last) = if rows {
            (range.first_row, range.last_row)
        } else {
            (range.first_col, range.last_col)
        };
        if last - first >= MAX_STYLED_LINES {
            return Ok(());
        }
        let mut lines = Vec::new();
        for i in first..=last {
            let i = i as i32;
            let current = if rows {
                self.model().get_row_style(range.sheet, i)
            } else {
                self.model().get_column_style(range.sheet, i)
            }
            .map_err(EngineError::Engine)?;
            lines.push((i, patch_style(current.unwrap_or_default(), patch)));
        }
        self.user
            .set_lines_style(range.sheet, rows, &lines)
            .map_err(EngineError::Engine)
    }
}

/// `s` with the patch applied.
fn patch_style(mut s: Style, p: &StylePatch) -> Style {
    {
        if let Some(v) = &p.font_name {
            s.font.name = v.clone();
        }
        if let Some(v) = p.font_size {
            s.font.sz = v.round() as i32;
        }
        if let Some(v) = p.bold {
            s.font.b = v;
        }
        if let Some(v) = p.italic {
            s.font.i = v;
        }
        if let Some(v) = p.underline {
            s.font.u = v;
        }
        if let Some(v) = p.strike {
            s.font.strike = v;
        }
        if let Some(v) = &p.color {
            s.font.color = color_to(v);
        }
        if let Some(v) = &p.fill {
            s.fill.color = color_to(v);
        }
        if p.h_align.is_some() || p.v_align.is_some() || p.wrap.is_some() {
            let mut a: Alignment = s.alignment.clone().unwrap_or_default();
            if let Some(v) = p.h_align {
                a.horizontal = h_to(v);
            }
            if let Some(v) = p.v_align {
                a.vertical = v_to(v);
            }
            if let Some(v) = p.wrap {
                a.wrap_text = v;
            }
            s.alignment = (a != Alignment::default()).then_some(a);
        }
        if let Some(v) = &p.num_fmt {
            // IronCalc knows the built-in "general" only in lower case; any other spelling
            // would be saved as a custom format.
            s.num_fmt = if v.eq_ignore_ascii_case("general") {
                "general".to_string()
            } else {
                v.clone()
            };
        }
        if let Some(v) = &p.border_left {
            s.border.left = border_to(v);
        }
        if let Some(v) = &p.border_right {
            s.border.right = border_to(v);
        }
        if let Some(v) = &p.border_top {
            s.border.top = border_to(v);
        }
        if let Some(v) = &p.border_bottom {
            s.border.bottom = border_to(v);
        }
    }
    s
}
