//! Page setup in xlsx: read from each worksheet (`pageSetup`, `pageMargins`,
//! `printOptions`, `headerFooter`, page breaks, `fitToPage`) and the print
//! area / titles defined names of `workbook.xml`; written back for the sheets
//! whose setup was changed in the app (other sheets keep the file's XML).

use std::collections::HashMap;
use std::io::Cursor;

use bubu_engine::Engine;
use bubu_model::{Margins, Orientation, PageSetup, Paper, Scaling};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::restore::{attr, read_part, sheet_parts, Zip};

fn num(e: &quick_xml::events::BytesStart, key: &str) -> Option<f64> {
    attr(e, key).and_then(|v| v.parse().ok())
}

fn flag(e: &quick_xml::events::BytesStart, key: &str) -> Option<bool> {
    attr(e, key).map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

/// The page setup stored in one worksheet's XML; None if it has none.
pub(crate) fn read_page_setup(xml: &str) -> Result<Option<PageSetup>, String> {
    let mut reader = Reader::from_str(xml);
    let mut s = PageSetup::default();
    let mut found = false;
    let mut fit_to_page = false;
    let (mut fit_w, mut fit_h, mut scale) = (1u32, 1u32, 100u32);
    let mut in_breaks: Option<bool> = None; // Some(true) = rows
    let mut text_of: Option<&'static str> = None;
    loop {
        let ev = reader.read_event().map_err(|e| e.to_string())?;
        match &ev {
            Event::Eof => break,
            Event::Start(e) | Event::Empty(e) => match e.local_name().as_ref() {
                "pageSetUpPr" => fit_to_page = flag(e, "fitToPage").unwrap_or(false),
                "pageMargins" => {
                    found = true;
                    let d = Margins::default();
                    s.margins = Margins {
                        left: num(e, "left").unwrap_or(d.left),
                        right: num(e, "right").unwrap_or(d.right),
                        top: num(e, "top").unwrap_or(d.top),
                        bottom: num(e, "bottom").unwrap_or(d.bottom),
                        header: num(e, "header").unwrap_or(d.header),
                        footer: num(e, "footer").unwrap_or(d.footer),
                    };
                }
                "pageSetup" => {
                    found = true;
                    if let Some(p) = num(e, "paperSize").and_then(|c| Paper::from_code(c as u32)) {
                        s.paper = p;
                    }
                    if attr(e, "orientation").as_deref() == Some("landscape") {
                        s.orientation = Orientation::Landscape;
                    }
                    scale = num(e, "scale").map_or(100, |v| v as u32);
                    fit_w = num(e, "fitToWidth").map_or(1, |v| v as u32);
                    fit_h = num(e, "fitToHeight").map_or(1, |v| v as u32);
                    if flag(e, "useFirstPageNumber").unwrap_or(false) {
                        s.first_page_number = num(e, "firstPageNumber").map(|v| v as u32);
                    }
                }
                "printOptions" => {
                    found = true;
                    s.center_horizontally = flag(e, "horizontalCentered").unwrap_or(false);
                    s.center_vertically = flag(e, "verticalCentered").unwrap_or(false);
                    s.gridlines = flag(e, "gridLines").unwrap_or(false);
                }
                "rowBreaks" => in_breaks = Some(true),
                "colBreaks" => in_breaks = Some(false),
                "brk" => {
                    found = true;
                    if let (Some(rows), Some(id)) = (in_breaks, num(e, "id")) {
                        let list = if rows {
                            &mut s.row_breaks
                        } else {
                            &mut s.col_breaks
                        };
                        list.push(id as u32);
                    }
                }
                "headerFooter" => {
                    // The file's own header and footer, even empty, replace the default footer.
                    found = true;
                    s.header.clear();
                    s.footer.clear();
                }
                "oddHeader" => text_of = Some("header"),
                "oddFooter" => text_of = Some("footer"),
                _ => {}
            },
            Event::Text(t) => {
                if let Some(which) = text_of {
                    let text: &str = t;
                    found = true;
                    if which == "header" {
                        s.header.push_str(text);
                    } else {
                        s.footer.push_str(text);
                    }
                }
            }
            Event::GeneralRef(r) => {
                if let Some(which) = text_of {
                    let c = match r.as_ref() {
                        "amp" => "&",
                        "lt" => "<",
                        "gt" => ">",
                        "quot" => "\"",
                        "apos" => "'",
                        _ => "",
                    };
                    if which == "header" {
                        s.header.push_str(c);
                    } else {
                        s.footer.push_str(c);
                    }
                }
            }
            Event::End(e) => match e.local_name().as_ref() {
                "rowBreaks" | "colBreaks" => in_breaks = None,
                "oddHeader" | "oddFooter" => text_of = None,
                _ => {}
            },
            _ => {}
        }
    }
    if fit_to_page {
        found = true;
        s.scaling = Scaling::Fit {
            wide: fit_w,
            tall: fit_h,
        };
    } else {
        s.scaling = Scaling::Percent {
            percent: scale.clamp(10, 400),
        };
    }
    s.row_breaks.sort_unstable();
    s.row_breaks.dedup();
    s.col_breaks.sort_unstable();
    s.col_breaks.dedup();
    Ok(found.then_some(s))
}

/// `(sheet index, name, formula)` of the defined names in `workbook.xml`.
pub(crate) fn read_defined_names(workbook: &str) -> Result<Vec<(Option<u32>, String, String)>, String> {
    let mut reader = Reader::from_str(workbook);
    let mut out = Vec::new();
    let mut current: Option<(Option<u32>, String, String)> = None;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Eof => break,
            Event::Start(e) if e.local_name().as_ref() == "definedName" => {
                let scope = attr(&e, "localSheetId").and_then(|v| v.parse().ok());
                current = Some((scope, attr(&e, "name").unwrap_or_default(), String::new()));
            }
            Event::Text(t) => {
                if let Some(c) = current.as_mut() {
                    c.2.push_str(&t);
                }
            }
            Event::GeneralRef(r) => {
                if let Some(c) = current.as_mut() {
                    c.2.push_str(match r.as_ref() {
                        "amp" => "&",
                        "apos" => "'",
                        "quot" => "\"",
                        "lt" => "<",
                        "gt" => ">",
                        _ => "",
                    });
                }
            }
            Event::End(e) if e.local_name().as_ref() == "definedName" => {
                if let Some(c) = current.take() {
                    out.push(c);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Gives the engine the page setup, print area and print titles of the file it
/// was opened from (`bytes`), and takes the print names out of IronCalc's ones.
pub fn load_print_settings(engine: &mut Engine, bytes: &[u8]) -> Result<(), String> {
    let mut zip = Zip::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let parts: HashMap<String, String> = sheet_parts(&mut zip)?;
    for (i, sheet) in engine.sheets().into_iter().enumerate() {
        let Some(path) = parts.get(&sheet.name) else {
            continue;
        };
        if let Some(xml) = read_part(&mut zip, path)? {
            if let Some(setup) = read_page_setup(&xml)? {
                engine
                    .load_page_setup(i as u32, setup)
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    let workbook = read_part(&mut zip, "xl/workbook.xml")?.unwrap_or_default();
    let names = read_defined_names(&workbook)?;
    let count = engine.sheet_count() as u32;
    let read: Vec<(u32, &str, &str)> = names
        .iter()
        .filter_map(|(scope, n, f)| scope.filter(|s| *s < count).map(|s| (s, n.as_str(), f.as_str())))
        .collect();
    engine.take_print_names(&read).map_err(|e| e.to_string())
}

fn fmt_num(v: f64) -> String {
    let s = format!("{v:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Sets (or removes, with None) an attribute of a serialised start tag.
fn set_attr(tag: &str, key: &str, value: Option<&str>) -> String {
    let needle = format!(" {key}=\"");
    let mut out = match tag.find(&needle) {
        Some(start) => {
            let rest = &tag[start + needle.len()..];
            let end = rest.find('"').map_or(tag.len(), |e| start + needle.len() + e + 1);
            format!("{}{}", &tag[..start], &tag[end..])
        }
        None => tag.to_string(),
    };
    if let Some(v) = value {
        let at = out.find("/>").or_else(|| out.rfind('>')).unwrap_or(out.len());
        out.insert_str(at, &format!(" {key}=\"{v}\""));
    }
    out
}

/// `<pageSetup …/>` for `setup`, keeping the other attributes of the file's tag.
pub(crate) fn page_setup_tag(setup: &PageSetup, original: Option<&str>) -> String {
    let mut tag = original
        .filter(|t| t.starts_with("<pageSetup"))
        .map(|t| t.to_string())
        .unwrap_or_else(|| "<pageSetup/>".into());
    let (scale, wide, tall) = match setup.scaling {
        Scaling::Percent { percent } => (Some(percent.clamp(10, 400).to_string()), None, None),
        Scaling::Fit { wide, tall } => (None, Some(wide.to_string()), Some(tall.to_string())),
    };
    let first = setup.first_page_number.map(|n| n.to_string());
    let orientation = match setup.orientation {
        Orientation::Portrait => "portrait",
        Orientation::Landscape => "landscape",
    };
    for (k, v) in [
        ("paperSize", Some(setup.paper.code().to_string())),
        ("scale", scale),
        ("firstPageNumber", first.clone()),
        ("fitToWidth", wide),
        ("fitToHeight", tall),
        ("orientation", Some(orientation.to_string())),
        ("useFirstPageNumber", first.map(|_| "1".to_string())),
    ] {
        tag = set_attr(&tag, k, v.as_deref());
    }
    tag
}

fn breaks_xml(element: &str, breaks: &[u32], max: u32) -> Option<String> {
    if breaks.is_empty() {
        return None;
    }
    let items: String = breaks
        .iter()
        .map(|id| format!("<brk id=\"{id}\" max=\"{max}\" man=\"1\"/>"))
        .collect();
    Some(format!(
        "<{element} count=\"{n}\" manualBreakCount=\"{n}\">{items}</{element}>",
        n = breaks.len()
    ))
}

/// The worksheet elements written for an edited setup, by element name; None removes the element.
/// `<headerFooter>` for an edited setup. The original element is kept when its
/// header and footer are unchanged (it may hold first-page or even-page
/// variants the app does not edit); an empty one keeps a cleared footer
/// cleared when the file is opened again.
fn header_footer_xml(setup: &PageSetup, original: Option<&str>) -> String {
    if let Some(xml) = original {
        let wrapped = format!("<worksheet>{xml}</worksheet>");
        if let Ok(Some(old)) = read_page_setup(&wrapped) {
            if old.header == setup.header && old.footer == setup.footer {
                return xml.to_string();
            }
        }
    }
    let escape = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut xml = String::from("<headerFooter>");
    if !setup.header.is_empty() {
        xml.push_str(&format!("<oddHeader>{}</oddHeader>", escape(&setup.header)));
    }
    if !setup.footer.is_empty() {
        xml.push_str(&format!("<oddFooter>{}</oddFooter>", escape(&setup.footer)));
    }
    if xml.len() == "<headerFooter>".len() {
        return "<headerFooter/>".into();
    }
    xml + "</headerFooter>"
}

pub(crate) fn page_elements(
    setup: &PageSetup,
    original_page_setup: Option<&str>,
    original_header_footer: Option<&str>,
) -> Vec<(&'static str, Option<String>)> {
    let m = &setup.margins;
    let print_options =
        (setup.center_horizontally || setup.center_vertically || setup.gridlines).then(|| {
            let mut tag = "<printOptions/>".to_string();
            for (k, on) in [
                ("horizontalCentered", setup.center_horizontally),
                ("verticalCentered", setup.center_vertically),
                ("gridLines", setup.gridlines),
            ] {
                if on {
                    tag = set_attr(&tag, k, Some("1"));
                }
            }
            tag
        });
    vec![
        ("printOptions", print_options),
        (
            "pageMargins",
            Some(format!(
                "<pageMargins left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\" header=\"{}\" footer=\"{}\"/>",
                fmt_num(m.left),
                fmt_num(m.right),
                fmt_num(m.top),
                fmt_num(m.bottom),
                fmt_num(m.header),
                fmt_num(m.footer)
            )),
        ),
        ("pageSetup", Some(page_setup_tag(setup, original_page_setup))),
        ("headerFooter", Some(header_footer_xml(setup, original_header_footer))),
        ("rowBreaks", breaks_xml("rowBreaks", &setup.row_breaks, 16383)),
        ("colBreaks", breaks_xml("colBreaks", &setup.col_breaks, 1_048_575)),
    ]
}

/// `sheetPr` with `<pageSetUpPr fitToPage>` set or cleared for the scaling.
pub(crate) fn with_fit_to_page(sheet_pr: Option<&str>, fit: bool) -> Option<String> {
    let base = sheet_pr.unwrap_or("<sheetPr/>").to_string();
    let base = match base.find("<pageSetUpPr") {
        Some(start) => {
            let end = base[start..].find("/>").map_or(base.len(), |e| start + e + 2);
            let tag = set_attr(&base[start..end], "fitToPage", fit.then_some("1"));
            format!("{}{}{}", &base[..start], tag, &base[end..])
        }
        None if fit => {
            let open_end = base.find('>')?;
            if base[..open_end].ends_with('/') {
                format!(
                    "{}><pageSetUpPr fitToPage=\"1\"/></sheetPr>",
                    &base[..open_end - 1]
                )
            } else if let Some(close) = base.find("</sheetPr>") {
                // pageSetUpPr comes after tabColor and outlinePr.
                format!(
                    "{}<pageSetUpPr fitToPage=\"1\"/>{}",
                    &base[..close],
                    &base[close..]
                )
            } else {
                base
            }
        }
        None => base,
    };
    if sheet_pr.is_none() && !fit {
        return None;
    }
    Some(base)
}

#[cfg(test)]
#[path = "tests_page_setup.rs"]
mod tests;
