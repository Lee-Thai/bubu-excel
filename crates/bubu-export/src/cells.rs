//! Drawing the cells of one page: fills and data bars, gridlines, borders,
//! then text (clipped to the cell, or spilling over empty neighbours).

use std::collections::HashMap;

use bubu_engine::{Engine, FILL_MARK};
use bubu_model::{CellAddr, CellRange, CellStyle, CellValue, DataBar, HAlign};
use krilla::surface::Surface;

use crate::draw::{self, parse_color, BLACK, GRIDLINE};
use crate::fonts::FontBook;
use crate::grid::Grid;
use crate::paginate::Page;
use crate::text::{self, Kind, PAD};
use crate::Result;

/// Where each row and column of the page lies, in unscaled points from the page origin.
struct Geometry {
    xs: HashMap<u32, (f64, f64)>,
    ys: HashMap<u32, (f64, f64)>,
}

impl Geometry {
    fn new(page: &Page) -> Self {
        let place = |items: &[crate::paginate::Item]| {
            let mut at = 0.0;
            items
                .iter()
                .map(|i| {
                    let p = (i.index, (at, i.size));
                    at += i.size;
                    p
                })
                .collect()
        };
        Self {
            xs: place(&page.cols),
            ys: place(&page.rows),
        }
    }

    /// The part of `m` on this page.
    fn rect(&self, m: &CellRange) -> Option<(f64, f64, f64, f64)> {
        let span = |map: &HashMap<u32, (f64, f64)>, a: u32, b: u32| {
            let v: Vec<(f64, f64)> = (a..=b).filter_map(|i| map.get(&i).copied()).collect();
            let start = v.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
            let end = v.iter().map(|p| p.0 + p.1).fold(f64::NEG_INFINITY, f64::max);
            (!v.is_empty()).then_some((start, end - start))
        };
        let (x, w) = span(&self.xs, m.first_col, m.last_col)?;
        let (y, h) = span(&self.ys, m.first_row, m.last_row)?;
        Some((x, y, w, h))
    }
}

/// x, y, width, height in points.
type Rect = (f64, f64, f64, f64);

struct Cell {
    style: CellStyle,
    bar: Option<DataBar>,
    value: CellValue,
}

pub fn draw_cells(
    s: &mut Surface,
    engine: &Engine,
    grid: &Grid,
    page: &Page,
    gridlines: bool,
    fonts: &mut FontBook,
) -> Result<()> {
    let g = Geometry::new(page);
    let sheet = grid.sheet;
    let mut cells = HashMap::new();
    for r in &page.rows {
        for c in &page.cols {
            let addr = CellAddr::new(sheet, r.index, c.index);
            let (style, bar) = engine.cell_look(addr).map_err(crate::ExportError::engine)?;
            let value = engine.value(addr).unwrap_or(CellValue::Empty);
            cells.insert((r.index, c.index), Cell { style, bar, value });
        }
    }
    let (width, height) = (page.width(), page.height());
    if gridlines {
        for (x, w) in g.xs.values() {
            draw::line(s, (x + w, 0.0), (x + w, height), 0.25, GRIDLINE, None);
        }
        for (y, h) in g.ys.values() {
            draw::line(s, (0.0, y + h), (width, y + h), 0.25, GRIDLINE, None);
        }
        draw::line(s, (0.0, 0.0), (width, 0.0), 0.25, GRIDLINE, None);
        draw::line(s, (0.0, 0.0), (0.0, height), 0.25, GRIDLINE, None);
    }
    // Each drawn box: its anchor cell and its rectangle (a merged area counts once).
    let mut boxes: Vec<(u32, u32, Rect, bool)> = Vec::new();
    for r in &page.rows {
        for c in &page.cols {
            let (x, w) = g.xs[&c.index];
            let (y, h) = g.ys[&r.index];
            match grid.merged.iter().find(|m| m.contains(r.index, c.index)) {
                Some(m) => {
                    let first_here = (m.first_row..=r.index).all(|i| i == r.index || !g.ys.contains_key(&i))
                        && (m.first_col..=c.index).all(|i| i == c.index || !g.xs.contains_key(&i));
                    if first_here {
                        if let Some(rect) = g.rect(m) {
                            boxes.push((m.first_row, m.first_col, rect, true));
                        }
                    }
                }
                None => boxes.push((r.index, c.index, (x, y, w, h), false)),
            }
        }
    }
    for &(row, col, (x, y, w, h), merged) in &boxes {
        let look = cells.get(&(row, col));
        let anchor_style;
        let (style, bar) = match look {
            Some(c) => (&c.style, c.bar.as_ref()),
            None => {
                // Anchor of a merge that started on an earlier page.
                anchor_style = engine
                    .cell_look(CellAddr::new(sheet, row, col))
                    .map_err(crate::ExportError::engine)?;
                (&anchor_style.0, anchor_style.1.as_ref())
            }
        };
        match style.fill.as_deref().and_then(parse_color) {
            Some(fill) => draw::fill_rect(s, x, y, w, h, fill),
            None if merged && gridlines => {
                draw::fill_rect(s, x + 0.2, y + 0.2, w - 0.4, h - 0.4, (255, 255, 255))
            }
            None => {}
        }
        if let Some(bar) = bar {
            let from = x + w * bar.axis;
            let to = x + w * bar.value;
            let c = parse_color(if bar.value < bar.axis {
                &bar.negative_color
            } else {
                &bar.color
            });
            draw::fill_rect(
                s,
                from.min(to),
                y + 1.0,
                (to - from).abs(),
                h - 2.0,
                c.unwrap_or(BLACK),
            );
        }
    }
    for r in &page.rows {
        for c in &page.cols {
            let (x, w) = g.xs[&c.index];
            let (y, h) = g.ys[&r.index];
            let b = &cells[&(r.index, c.index)].style.borders;
            if let Some(l) = &b.top {
                draw::border(s, l, (x, y), (x + w, y), (0.0, 1.0));
            }
            if let Some(l) = &b.bottom {
                draw::border(s, l, (x, y + h), (x + w, y + h), (0.0, -1.0));
            }
            if let Some(l) = &b.left {
                draw::border(s, l, (x, y), (x, y + h), (1.0, 0.0));
            }
            if let Some(l) = &b.right {
                draw::border(s, l, (x + w, y), (x + w, y + h), (-1.0, 0.0));
            }
        }
    }
    for &(row, col, rect, merged) in &boxes {
        let addr = CellAddr::new(sheet, row, col);
        let (style, bar, value) = match cells.get(&(row, col)) {
            Some(c) => (c.style.clone(), c.bar.clone(), c.value.clone()),
            None => {
                let (style, bar) = engine.cell_look(addr).map_err(crate::ExportError::engine)?;
                (style, bar, engine.value(addr).unwrap_or(CellValue::Empty))
            }
        };
        if matches!(value, CellValue::Empty) || bar.as_ref().is_some_and(|b| !b.show_value) {
            continue;
        }
        let spill = if merged || style.wrap || !matches!(value, CellValue::Text(_)) {
            rect
        } else {
            spill_rect(&g, page, &cells, grid, row, col, &style, rect)
        };
        draw_text(s, engine, addr, &style, &value, rect, spill, fonts)?;
    }
    Ok(())
}

/// The box a text may use: its cell grown over empty neighbours on the side it spills to.
#[allow(clippy::too_many_arguments)]
fn spill_rect(
    g: &Geometry,
    page: &Page,
    cells: &HashMap<(u32, u32), Cell>,
    grid: &Grid,
    row: u32,
    col: u32,
    style: &CellStyle,
    (x, y, w, h): (f64, f64, f64, f64),
) -> (f64, f64, f64, f64) {
    let free = |c: u32| {
        cells
            .get(&(row, c))
            .is_some_and(|cell| matches!(cell.value, CellValue::Empty))
            && grid.merged.iter().all(|m| !m.contains(row, c))
    };
    let order: Vec<u32> = page.cols.iter().map(|c| c.index).collect();
    let Some(at) = order.iter().position(|&c| c == col) else {
        return (x, y, w, h);
    };
    let (mut left, mut right) = (x, x + w);
    let align = style.h_align;
    if matches!(align, HAlign::General | HAlign::Left | HAlign::Center) {
        for &c in order[at + 1..].iter().take_while(|&&c| free(c)) {
            right = g.xs[&c].0 + g.xs[&c].1;
        }
    }
    if matches!(align, HAlign::Right | HAlign::Center) {
        for &c in order[..at].iter().rev().take_while(|&&c| free(c)) {
            left = g.xs[&c].0;
        }
    }
    (left, y, right - left, h)
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    s: &mut Surface,
    engine: &Engine,
    addr: CellAddr,
    style: &CellStyle,
    value: &CellValue,
    (x, y, w, h): (f64, f64, f64, f64),
    (sx, _, sw, _): (f64, f64, f64, f64),
    fonts: &mut FontBook,
) -> Result<()> {
    let display = engine.cell_display(addr).map_err(crate::ExportError::engine)?;
    let kind = match value {
        CellValue::Number(_) => Kind::Number,
        CellValue::Text(_) => Kind::Text,
        _ => Kind::Other,
    };
    let size = if style.font_size > 0.0 {
        style.font_size
    } else {
        11.0
    };
    let face = fonts.face(&style.font_name, style.bold, style.italic, &display.text)?;
    let color = display
        .color
        .as_deref()
        .or(style.color.as_deref())
        .and_then(parse_color)
        .unwrap_or(BLACK);
    let inner = w - 2.0 * PAD;
    let align = text::h_align(style.h_align, kind);
    // Accounting formats: the part before the fill mark sits left, the rest right.
    let parts: Option<(String, String)> = display
        .text
        .split_once(FILL_MARK)
        .map(|(a, b)| (a.to_string(), b.replace(FILL_MARK, "")));
    let full = display.text.replace(FILL_MARK, "");
    let lines = if style.wrap && kind == Kind::Text {
        text::wrap(&face, size, &full, inner.max(1.0))
    } else if kind == Kind::Number && face.width(&full, size) > inner {
        vec![text::hashes(&face, size, inner)]
    } else {
        vec![full.clone()]
    };
    let clipped = draw::push_clip(s, sx, y, sw, h);
    let mut baseline = text::first_baseline(style.v_align, &face, size, y, h, lines.len());
    let line_h = text::line_height(&face, size);
    for line in &lines {
        let lw = face.width(line, size);
        let lx = match (&parts, lines.len()) {
            (Some(_), 1) if !line.starts_with('#') => x + PAD,
            _ => text::line_x(align, x, w, lw),
        };
        match (&parts, lines.len()) {
            (Some((left, right)), 1) if !line.starts_with('#') => {
                draw::text(s, &face, size, lx, baseline, left, color);
                let rw = face.width(right, size);
                draw::text(s, &face, size, x + w - PAD - rw, baseline, right, color);
            }
            _ => draw::text(s, &face, size, lx, baseline, line, color),
        }
        if style.underline {
            let uy = baseline + size * 0.1;
            draw::line(s, (lx, uy), (lx + lw, uy), size * 0.05, color, None);
        }
        if style.strike {
            let sy = baseline - size * 0.3;
            draw::line(s, (lx, sy), (lx + lw, sy), size * 0.05, color, None);
        }
        baseline += line_h;
    }
    if clipped {
        s.pop();
    }
    Ok(())
}
