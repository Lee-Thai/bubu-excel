//! AutoFilter in the file: `<autoFilter ref="A1:C9">` with, per filtered column, the
//! texts Excel shows. IronCalc neither reads nor writes it; the engine keeps the
//! settings (bubu-engine filter.rs) and the save writes them back here.

use std::collections::HashMap;
use std::io::Cursor;

use bubu_engine::Engine;
use bubu_model::{column_to_letters, CellRange};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::restore::{attr, read_part, sheet_parts, Zip};

/// AutoFilter of one sheet, as stored in the file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FilterPlan {
    /// (first row, first column, last row, last column), 1-based.
    pub area: (u32, u32, u32, u32),
    /// Per filtered column (offset from the first column): the texts shown ("" = blanks).
    pub shown: Vec<(u32, Vec<String>)>,
}

/// "C12" → (row 12, column 3).
fn parse_cell(s: &str) -> Option<(u32, u32)> {
    let s = s.replace('$', "");
    let split = s.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = s.split_at(split);
    if letters.is_empty() {
        return None;
    }
    let mut col = 0u32;
    for c in letters.chars() {
        col = col * 26 + (c.to_ascii_uppercase() as u32).checked_sub('A' as u32)? + 1;
    }
    Some((digits.parse().ok()?, col))
}

fn parse_ref(r: &str) -> Option<(u32, u32, u32, u32)> {
    let (a, b) = r.split_once(':').unwrap_or((r, r));
    let ((r1, c1), (r2, c2)) = (parse_cell(a)?, parse_cell(b)?);
    Some((r1.min(r2), c1.min(c2), r1.max(r2), c1.max(c2)))
}

/// Reads the AutoFilter of one worksheet XML. Criteria other than lists of values
/// (custom, top 10, colour…) are not kept: those columns show as unfiltered.
fn read_filter(xml: &str) -> Result<Option<FilterPlan>, String> {
    let mut reader = Reader::from_str(xml);
    let mut plan: Option<FilterPlan> = None;
    let mut column: Option<(u32, Vec<String>, bool)> = None;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) | Event::Empty(e) => match e.local_name().as_ref() {
                "autoFilter" => {
                    let area = attr(&e, "ref").as_deref().and_then(parse_ref);
                    plan = area.map(|area| FilterPlan {
                        area,
                        shown: Vec::new(),
                    });
                }
                "filterColumn" if plan.is_some() => {
                    column = attr(&e, "colId")
                        .and_then(|c| c.parse().ok())
                        .map(|c| (c, Vec::new(), false));
                }
                "filters" => {
                    if let Some(col) = column.as_mut() {
                        col.2 = true;
                        if attr(&e, "blank").is_some_and(|b| b == "1" || b == "true") {
                            col.1.push(String::new());
                        }
                    }
                }
                "filter" => {
                    if let (Some(col), Some(v)) = (column.as_mut(), attr(&e, "val")) {
                        col.1.push(v);
                    }
                }
                _ => {}
            },
            Event::End(e) => match e.local_name().as_ref() {
                "filterColumn" => {
                    if let (Some(p), Some((c, shown, true))) = (plan.as_mut(), column.take()) {
                        p.shown.push((c, shown));
                    }
                }
                "autoFilter" => return Ok(plan),
                _ => {}
            },
            Event::Eof => return Ok(plan),
            _ => {}
        }
    }
}

/// Sheet name → AutoFilter, for the sheets of the package `bytes` that have one.
pub fn auto_filters(bytes: &[u8]) -> Result<HashMap<String, FilterPlan>, String> {
    let mut zip = Zip::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for (name, path) in sheet_parts(&mut zip)? {
        if let Some(xml) = read_part(&mut zip, &path)? {
            if let Some(plan) = read_filter(&xml)? {
                out.insert(name, plan);
            }
        }
    }
    Ok(out)
}

/// Gives the engine the AutoFilters of the file it was opened from (`bytes`).
pub fn load_auto_filters(engine: &mut Engine, bytes: &[u8]) -> Result<(), String> {
    let found = auto_filters(bytes)?;
    for (i, sheet) in engine.sheets().into_iter().enumerate() {
        let Some(plan) = found.get(&sheet.name) else {
            continue;
        };
        let (r1, c1, r2, c2) = plan.area;
        let shown: Vec<(u32, Vec<String>)> =
            plan.shown.iter().map(|(off, v)| (c1 + off, v.clone())).collect();
        engine
            .load_auto_filter(i as u32, CellRange::new(i as u32, r1, c1, r2, c2), &shown)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Opens an xlsx file in the engine, with what IronCalc does not read itself
/// (AutoFilter, data validation).
pub fn open_workbook(path: &std::path::Path) -> Result<Engine, String> {
    let mut engine = Engine::open_xlsx(path).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    crate::border_styles::load_border_styles(&mut engine, &bytes)?;
    load_auto_filters(&mut engine, &bytes)?;
    crate::validations::load_validations(&mut engine, &bytes)?;
    crate::page_setup::load_print_settings(&mut engine, &bytes)?;
    Ok(engine)
}

/// The engine's AutoFilter of `sheet` as stored in the file.
pub(crate) fn filter_plan(engine: &Engine, sheet: u32) -> Option<FilterPlan> {
    let f = engine.auto_filter(sheet)?;
    let r = f.range;
    let shown = f
        .hidden
        .keys()
        .map(|&col| {
            let texts = engine.filter_values(sheet, col).unwrap_or_default();
            let keep = texts.into_iter().filter(|v| v.shown).map(|v| v.text).collect();
            (col - r.first_col, keep)
        })
        .collect();
    // Write the range grown over rows filled since it was set, as the filter sees it.
    let last_row = engine
        .auto_filter_extent(sheet)
        .ok()
        .flatten()
        .map_or(r.last_row, |e| e.last_row);
    Some(FilterPlan {
        area: (r.first_row, r.first_col, last_row, r.last_col),
        shown,
    })
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `<autoFilter …>` XML for a plan.
pub(crate) fn filter_xml(plan: &FilterPlan) -> String {
    let (r1, c1, r2, c2) = plan.area;
    let reference = format!("{}{r1}:{}{r2}", column_to_letters(c1), column_to_letters(c2));
    if plan.shown.is_empty() {
        return format!("<autoFilter ref=\"{reference}\"/>");
    }
    let mut xml = format!("<autoFilter ref=\"{reference}\">");
    for (col, shown) in &plan.shown {
        let blank = if shown.iter().any(String::is_empty) {
            " blank=\"1\""
        } else {
            ""
        };
        xml.push_str(&format!("<filterColumn colId=\"{col}\"><filters{blank}>"));
        for v in shown.iter().filter(|v| !v.is_empty()) {
            xml.push_str(&format!("<filter val=\"{}\"/>", escape(v)));
        }
        xml.push_str("</filters></filterColumn>");
    }
    xml.push_str("</autoFilter>");
    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_the_same_filter() {
        let plan = FilterPlan {
            area: (2, 2, 30, 5),
            shown: vec![
                (1, vec![String::new(), "Ân & Đức".into()]),
                (3, vec!["100".into()]),
            ],
        };
        let xml = filter_xml(&plan);
        assert_eq!(
            read_filter(&format!("<worksheet>{xml}</worksheet>")).unwrap(),
            Some(plan)
        );
        assert_eq!(parse_ref("$AA$10:B3"), Some((3, 2, 10, 27)));
    }

    #[test]
    fn criteria_it_cannot_keep_leave_the_column_unfiltered() {
        let xml = r#"<autoFilter ref="A1:C5"><filterColumn colId="2"><customFilters><customFilter operator="greaterThan" val="5"/></customFilters></filterColumn></autoFilter>"#;
        let plan = read_filter(xml).unwrap().unwrap();
        assert_eq!(plan.area, (1, 1, 5, 3));
        assert!(plan.shown.is_empty());
    }
}
