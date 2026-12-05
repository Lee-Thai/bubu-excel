//! `bubu-cli pdf`: lays out every visible sheet for printing and builds the
//! PDF in memory. Prints only counts per sheet index (pages, orientation,
//! paper, PDF size), never cell contents; the PDF is not written anywhere.

use std::time::Instant;

use bubu_engine::Engine;
use bubu_export::{page_count, pdf, PdfSheet, SheetDefaults};
use bubu_model::{Orientation, Scaling};

use crate::Options;

fn open(opts: &Options) -> Result<(Engine, Vec<u8>), String> {
    let is_xls = opts
        .file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("xls"));
    if is_xls {
        let (engine, report) = bubu_xlsx::open_xls(&opts.file)?;
        println!("xls: {} công thức giữ dạng giá trị", report.formulas_as_values);
        return Ok((engine, Vec::new()));
    }
    let engine = bubu_xlsx::open_workbook(&opts.file)?;
    let bytes = std::fs::read(&opts.file).map_err(|e| e.to_string())?;
    Ok((engine, bytes))
}

pub fn run(opts: &Options) -> Result<bool, String> {
    let (engine, bytes) = open(opts)?;
    let defaults = bubu_xlsx::sheet_defaults(&bytes).unwrap_or_default();
    let names = engine.sheet_names();
    let hidden = engine.sheet_hidden();
    let mut sheets = Vec::new();
    for (i, name) in names.iter().enumerate() {
        if hidden.get(i).copied().unwrap_or(false) {
            continue;
        }
        let d = defaults.get(name).copied().unwrap_or_default();
        let s = PdfSheet {
            sheet: i as u32,
            defaults: SheetDefaults {
                col_width: d.col_width,
                row_height: d.row_height,
            },
        };
        let setup = engine.page_setup(s.sheet).map_err(|e| e.to_string())?;
        let pages = page_count(&engine, &[s]).map_err(|e| e.to_string())?;
        let orientation = match setup.orientation {
            Orientation::Portrait => "dọc",
            Orientation::Landscape => "ngang",
        };
        let scaling = match setup.scaling {
            Scaling::Percent { percent } => format!("{percent}%"),
            Scaling::Fit { wide, tall } => format!("vừa {wide}x{tall} trang"),
        };
        let areas = engine.print_areas(s.sheet).map(|a| a.len()).unwrap_or(0);
        println!(
            "sheet {}: {pages} trang, {orientation}, {:?}, {scaling}, {areas} vùng in",
            i + 1,
            setup.paper
        );
        if pages > 0 {
            sheets.push(s);
        }
    }
    if sheets.is_empty() {
        println!("không có sheet nào để in");
        return Ok(true);
    }
    let start = Instant::now();
    let out = pdf(&engine, &sheets, "file.xlsx").map_err(|e| e.to_string())?;
    println!(
        "PDF: {} trang, {} KB, {} ms (không ghi ra đĩa)",
        out.pages,
        out.bytes.len() / 1024,
        start.elapsed().as_millis()
    );
    Ok(true)
}
