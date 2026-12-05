//! Puts back worksheet settings that IronCalc's xlsx writer drops: autofilter,
//! print settings (margins, page setup, header/footer, page breaks), sheet
//! properties (tab colour, fit to page) and the sheet's default column width
//! and row height. They are copied from the original file, matching sheets by
//! name, and re-serialised without namespaced attributes (those would point
//! at namespaces or package parts the saved file does not have).

use std::collections::HashMap;
use std::io::{Cursor, Read, Write};

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::defined_names::{print_names_xml, with_defined_names, without_empty_defined_names};
use crate::doc_props::without_empty_dates;
use crate::sheet_plan::{apply_plan, SheetPlan};

/// Where a copied element goes in IronCalc's worksheet XML.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Slot {
    /// Before `<dimension`.
    Start,
    /// Before `<cols>` / `<sheetData>`.
    BeforeData,
    /// Right after `</sheetData>`.
    AfterData,
    /// After `<conditionalFormatting>`, before `<hyperlinks>`.
    Validations,
    /// Before `<extLst` / `</worksheet>`.
    End,
}

/// Elements copied from the original sheet, in schema order within each slot.
pub(crate) const COPIED: &[(&str, Slot)] = &[
    ("sheetPr", Slot::Start),
    ("sheetFormatPr", Slot::BeforeData),
    ("autoFilter", Slot::AfterData),
    ("sortState", Slot::AfterData),
    ("dataValidations", Slot::Validations),
    ("printOptions", Slot::End),
    ("pageMargins", Slot::End),
    ("pageSetup", Slot::End),
    ("headerFooter", Slot::End),
    ("rowBreaks", Slot::End),
    ("colBreaks", Slot::End),
];

pub(crate) type Zip<R> = zip::ZipArchive<R>;

pub(crate) fn read_part<R: Read + std::io::Seek>(
    zip: &mut Zip<R>,
    name: &str,
) -> Result<Option<String>, String> {
    let mut entry = match zip.by_name(name) {
        Ok(e) => e,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut s = String::new();
    entry.read_to_string(&mut s).map_err(|e| e.to_string())?;
    Ok(Some(s))
}

pub(crate) fn attr(e: &BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .and_then(|a| {
            a.normalized_value(XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
}

fn attr_local(e: &BytesStart, local: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == local)
        .and_then(|a| {
            a.normalized_value(XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
}

/// Sheet name -> worksheet part path (e.g. "xl/worksheets/sheet1.xml").
pub(crate) fn sheet_parts<R: Read + std::io::Seek>(
    zip: &mut Zip<R>,
) -> Result<HashMap<String, String>, String> {
    let workbook = read_part(zip, "xl/workbook.xml")?.ok_or("thiếu xl/workbook.xml")?;
    let rels = read_part(zip, "xl/_rels/workbook.xml.rels")?.ok_or("thiếu workbook.xml.rels")?;
    let mut targets = HashMap::new();
    let mut reader = Reader::from_str(&rels);
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Empty(e) | Event::Start(e) if e.local_name().as_ref() == "Relationship" => {
                if let (Some(id), Some(t)) = (attr(&e, "Id"), attr(&e, "Target")) {
                    let path = match t.strip_prefix('/') {
                        Some(abs) => abs.to_string(),
                        None => format!("xl/{t}"),
                    };
                    targets.insert(id, path);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut out = HashMap::new();
    let mut reader = Reader::from_str(&workbook);
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Empty(e) | Event::Start(e) if e.local_name().as_ref() == "sheet" => {
                let name = attr(&e, "name");
                let id = attr_local(&e, "id");
                if let (Some(name), Some(path)) = (name, id.and_then(|i| targets.get(&i).cloned())) {
                    out.insert(name, path);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

/// Writes a start tag keeping only attributes without a namespace prefix.
fn write_tag(out: &mut String, e: &BytesStart, empty: bool) {
    out.push('<');
    out.push_str(e.name().as_ref());
    for a in e.attributes().flatten() {
        let key = a.key.as_ref();
        if key.contains(':') || key == "xmlns" {
            continue;
        }
        out.push(' ');
        out.push_str(key);
        out.push_str("=\"");
        // The raw value is still escaped, so it can be written back as is.
        out.push_str(&a.value.replace('"', "&quot;"));
        out.push('"');
    }
    out.push_str(if empty { "/>" } else { ">" });
}

/// A copied element: where it goes, its index in `COPIED`, its XML.
pub(crate) type Copied = Vec<(Slot, usize, String)>;

/// The copied elements of one original worksheet, serialised, per slot.
fn extract(sheet_xml: &str) -> Result<Copied, String> {
    let mut reader = Reader::from_str(sheet_xml);
    let mut found = Vec::new();
    let mut depth = 0usize;
    // (slot, order, buffer, depth inside the copied element, depth of a skipped subtree)
    let mut current: Option<(Slot, usize, String, usize)> = None;
    let mut skip_depth = 0usize;
    loop {
        let ev = reader.read_event().map_err(|e| e.to_string())?;
        match &ev {
            Event::Eof => break,
            Event::Start(e) | Event::Empty(e) => {
                let empty = matches!(ev, Event::Empty(_));
                if let Some((_, _, buf, inner)) = current.as_mut() {
                    if skip_depth > 0 || e.name().as_ref().contains(':') {
                        if !empty {
                            skip_depth += 1;
                        }
                    } else {
                        write_tag(buf, e, empty);
                        if !empty {
                            *inner += 1;
                        }
                    }
                } else if depth == 1 && !e.name().as_ref().contains(':') {
                    let local = e.local_name();
                    if let Some(i) = COPIED.iter().position(|(n, _)| *n == local.as_ref()) {
                        let mut buf = String::new();
                        write_tag(&mut buf, e, empty);
                        if empty {
                            found.push((COPIED[i].1, i, buf));
                        } else {
                            current = Some((COPIED[i].1, i, buf, 0));
                        }
                    }
                }
                if !empty {
                    depth += 1;
                }
            }
            Event::End(e) => {
                depth -= 1;
                if skip_depth > 0 {
                    skip_depth -= 1;
                } else if let Some((slot, i, mut buf, inner)) = current.take() {
                    buf.push_str("</");
                    buf.push_str(e.name().as_ref());
                    buf.push('>');
                    if inner == 0 {
                        found.push((slot, i, buf));
                    } else {
                        current = Some((slot, i, buf, inner - 1));
                    }
                }
            }
            Event::Text(t) => {
                if let (Some((_, _, buf, _)), 0) = (current.as_mut(), skip_depth) {
                    buf.push_str(t);
                }
            }
            Event::GeneralRef(r) => {
                if let (Some((_, _, buf, _)), 0) = (current.as_mut(), skip_depth) {
                    buf.push('&');
                    buf.push_str(r);
                    buf.push(';');
                }
            }
            _ => {}
        }
    }
    found.sort_by_key(|(_, i, _)| *i);
    Ok(found)
}

pub(crate) fn insert_before(xml: &mut String, markers: &[&str], text: &str) -> bool {
    for m in markers {
        if let Some(pos) = xml.find(m) {
            xml.insert_str(pos, text);
            return true;
        }
    }
    false
}

/// Adds the copied elements to IronCalc's worksheet XML. Elements the saved
/// sheet already has are left alone.
fn merge(saved: &str, copied: &[(Slot, usize, String)]) -> String {
    let mut xml = saved.to_string();
    for slot in [
        Slot::Start,
        Slot::BeforeData,
        Slot::AfterData,
        Slot::Validations,
        Slot::End,
    ] {
        let text: String = copied
            .iter()
            .filter(|(s, i, _)| *s == slot && !saved.contains(&format!("<{}", COPIED[*i].0)))
            .map(|(_, _, t)| t.as_str())
            .collect();
        if text.is_empty() {
            continue;
        }
        let _ = match slot {
            Slot::Start => insert_before(&mut xml, &["<dimension"], &text),
            Slot::BeforeData => insert_before(&mut xml, &["<cols>", "<sheetData"], &text),
            Slot::AfterData => match xml.find("</sheetData>") {
                Some(p) => {
                    xml.insert_str(p + "</sheetData>".len(), &text);
                    true
                }
                None => false,
            },
            // Before what IronCalc writes after the conditional formatting; the
            // End elements go in after, so they stay behind.
            Slot::Validations => insert_before(&mut xml, &["<hyperlinks", "<extLst", "</worksheet>"], &text),
            Slot::End => insert_before(&mut xml, &["<extLst", "</worksheet>"], &text),
        };
    }
    xml
}

/// Returns `saved` (an xlsx written by IronCalc) with the dropped worksheet
/// settings of `original` put back and the settings Bubu changes itself (tab
/// colour) written in. `sheets` says which original sheet each saved sheet
/// comes from (it may have been renamed) and what to change.
pub fn restore_dropped(
    original: Option<&[u8]>,
    saved: &[u8],
    sheets: &[SheetPlan],
) -> Result<Vec<u8>, String> {
    let mut orig = match original {
        Some(bytes) => Some(Zip::new(Cursor::new(bytes)).map_err(|e| e.to_string())?),
        None => None,
    };
    let mut new = Zip::new(Cursor::new(saved)).map_err(|e| e.to_string())?;
    let orig_parts = match orig.as_mut() {
        Some(z) => sheet_parts(z)?,
        None => HashMap::new(),
    };
    let new_parts = sheet_parts(&mut new)?;
    let mut replaced: HashMap<String, String> = HashMap::new();
    for (name, new_path) in &new_parts {
        let plan = sheets.iter().find(|p| &p.name == name);
        let from = plan.map_or(Some(name), |p| p.original.as_ref());
        let mut copied = Vec::new();
        if let (Some(z), Some(orig_path)) = (orig.as_mut(), from.and_then(|n| orig_parts.get(n))) {
            if let Some(orig_xml) = read_part(z, orig_path)? {
                copied = extract(&orig_xml)?;
            }
        }
        if let Some(plan) = plan {
            apply_plan(&mut copied, plan);
        }
        if copied.is_empty() {
            continue;
        }
        let Some(new_xml) = read_part(&mut new, new_path)? else {
            continue;
        };
        replaced.insert(new_path.clone(), merge(&new_xml, &copied));
    }

    if let Some(workbook) = read_part(&mut new, "xl/workbook.xml")? {
        let workbook = match print_names_xml(sheets) {
            Some(names) => with_defined_names(&workbook, &names),
            None => workbook,
        };
        replaced.insert("xl/workbook.xml".into(), without_empty_defined_names(workbook));
    }
    if let Some(core) = read_part(&mut new, "docProps/core.xml")? {
        replaced.insert("docProps/core.xml".into(), without_empty_dates(core));
    }

    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for i in 0..new.len() {
        let name = new
            .by_index(i)
            .map_err(|e| e.to_string())?
            .name()
            .map_err(|e| e.to_string())?
            .into_owned();
        out.start_file(name.as_str(), options)
            .map_err(|e| e.to_string())?;
        match replaced.get(&name) {
            Some(xml) => out.write_all(xml.as_bytes()).map_err(|e| e.to_string())?,
            None => {
                let mut entry = new.by_index(i).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(out.finish().map_err(|e| e.to_string())?.into_inner())
}
