//! The PDF: each sheet's print areas (or its used range) split into pages,
//! drawn at the page setup's scale with header and footer.

use bubu_engine::Engine;
use bubu_model::{CellRange, PageSetup, PrintTitles};
use krilla::geom::Transform;
use krilla::page::PageSettings;
use krilla::surface::Surface;
use krilla::Document;

use crate::cells::draw_cells;
use crate::draw::{self, BLACK};
use crate::fonts::FontBook;
use crate::grid::{used_range, Grid, SheetDefaults};
use crate::hf::{self, Fields};
use crate::paginate::{paginate, printable, Paged};
use crate::{ExportError, Result};

/// A sheet to print and its defaults from the file.
#[derive(Debug, Clone, Copy)]
pub struct PdfSheet {
    pub sheet: u32,
    pub defaults: SheetDefaults,
}

#[derive(Debug, Clone)]
pub struct PdfOutput {
    pub bytes: Vec<u8>,
    pub pages: usize,
}

/// One sheet laid out: its grid, setup and the pages of each print area.
struct SheetPages {
    name: String,
    grid: Grid,
    setup: PageSetup,
    areas: Vec<Paged>,
}

impl SheetPages {
    fn count(&self) -> usize {
        self.areas.iter().map(|a| a.pages.len()).sum()
    }
}

/// Print settings of a sheet: its page setup, print areas (empty for the
/// used range) and repeated rows/columns.
#[derive(Debug, Clone, Default)]
pub struct PrintSettings {
    pub setup: PageSetup,
    pub areas: Vec<CellRange>,
    pub titles: PrintTitles,
}

fn lay_out(engine: &Engine, s: &PdfSheet) -> Result<SheetPages> {
    let settings = PrintSettings {
        setup: engine.page_setup(s.sheet).map_err(ExportError::engine)?,
        areas: engine.print_areas(s.sheet).map_err(ExportError::engine)?,
        titles: engine.print_titles(s.sheet).map_err(ExportError::engine)?,
    };
    lay_out_with(engine, s, settings)
}

fn lay_out_with(engine: &Engine, s: &PdfSheet, settings: PrintSettings) -> Result<SheetPages> {
    let grid = Grid::new(engine, s.sheet, s.defaults)?;
    let PrintSettings {
        setup,
        mut areas,
        titles,
    } = settings;
    if areas.is_empty() {
        areas.extend(used_range(engine, s.sheet));
    }
    let areas = areas
        .iter()
        .map(|r| paginate(r, &setup, &titles, |i| grid.row_height(i), |i| grid.col_width(i)))
        .collect();
    let name = engine
        .sheet_names()
        .get(s.sheet as usize)
        .cloned()
        .unwrap_or_default();
    Ok(SheetPages {
        name,
        grid,
        setup,
        areas,
    })
}

/// Number of pages `s` would print on with `settings` instead of its own
/// (the page setup dialog before OK).
pub fn page_count_with(engine: &Engine, s: &PdfSheet, settings: PrintSettings) -> Result<usize> {
    lay_out_with(engine, s, settings).map(|p| p.count())
}

/// Number of pages the sheets print on.
pub fn page_count(engine: &Engine, sheets: &[PdfSheet]) -> Result<usize> {
    sheets.iter().map(|s| lay_out(engine, s).map(|p| p.count())).sum()
}

/// The PDF of `sheets`. `file_name` fills the `&F` header code.
pub fn pdf(engine: &Engine, sheets: &[PdfSheet], file_name: &str) -> Result<PdfOutput> {
    let laid: Vec<SheetPages> = sheets.iter().map(|s| lay_out(engine, s)).collect::<Result<_>>()?;
    let total: usize = laid.iter().map(SheetPages::count).sum();
    if total == 0 {
        return Err(ExportError::NothingToPrint);
    }
    let mut fonts = FontBook::system();
    let (date, time) = hf::now();
    let mut doc = Document::new();
    for sp in &laid {
        let (pw, ph) = sp.setup.paper_pt();
        let first = sp.setup.first_page_number.unwrap_or(1);
        let count = sp.count() as u32;
        let mut number = first;
        for area in &sp.areas {
            for page in &area.pages {
                let settings = PageSettings::from_wh(pw as f32, ph as f32)
                    .ok_or(ExportError::Pdf("page size".into()))?;
                let mut p = doc.start_page_with(settings);
                let mut s = p.surface();
                let m = &sp.setup.margins;
                let (aw, ah) = printable(&sp.setup);
                let (cw, ch) = (page.width() * area.scale, page.height() * area.scale);
                let mut x0 = m.left * 72.0;
                let mut y0 = m.top * 72.0;
                if sp.setup.center_horizontally {
                    x0 += ((aw - cw) / 2.0).max(0.0);
                }
                if sp.setup.center_vertically {
                    y0 += ((ah - ch) / 2.0).max(0.0);
                }
                s.push_transform(&Transform::from_row(
                    area.scale as f32,
                    0.0,
                    0.0,
                    area.scale as f32,
                    x0 as f32,
                    y0 as f32,
                ));
                draw_cells(&mut s, engine, &sp.grid, page, sp.setup.gridlines, &mut fonts)?;
                s.pop();
                let fields = Fields {
                    page: number,
                    pages: first + count - 1,
                    sheet: &sp.name,
                    file: file_name,
                    date: &date,
                    time: &time,
                };
                header_footer(&mut s, &sp.setup, &fields, &mut fonts)?;
                s.finish();
                p.finish();
                number += 1;
            }
        }
    }
    let bytes = doc.finish().map_err(|e| ExportError::Pdf(format!("{e:?}")))?;
    Ok(PdfOutput { bytes, pages: total })
}

fn header_footer(s: &mut Surface, setup: &PageSetup, f: &Fields, fonts: &mut FontBook) -> Result<()> {
    let (pw, ph) = setup.paper_pt();
    let m = &setup.margins;
    let (left, right) = (m.left * 72.0, pw - m.right * 72.0);
    for (code, top) in [(&setup.header, true), (&setup.footer, false)] {
        let sections = hf::expand(code, f);
        if sections.is_empty() {
            continue;
        }
        let size = sections.size.unwrap_or(11.0);
        let all = format!("{}{}{}", sections.left, sections.center, sections.right);
        let face = fonts.face("Calibri", false, false, &all)?;
        let baseline = if top {
            m.header * 72.0 + face.ascent * size
        } else {
            ph - m.footer * 72.0 - face.descent * size
        };
        draw::text(s, &face, size, left, baseline, &sections.left, BLACK);
        let cw = face.width(&sections.center, size);
        draw::text(s, &face, size, (pw - cw) / 2.0, baseline, &sections.center, BLACK);
        let rw = face.width(&sections.right, size);
        draw::text(s, &face, size, right - rw, baseline, &sections.right, BLACK);
    }
    Ok(())
}
