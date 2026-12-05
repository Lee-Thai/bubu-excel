//! Defined names in workbook.xml: print areas and titles of the saved
//! sheets, and no empty `<definedNames>` block.

use crate::restore::insert_before;
use crate::sheet_plan::SheetPlan;

fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `<definedName>` elements for the print areas and titles of the saved sheets
/// (`localSheetId` is the sheet's position); None if there are none.
pub(crate) fn print_names_xml(sheets: &[SheetPlan]) -> Option<String> {
    let mut out = String::new();
    for (i, plan) in sheets.iter().enumerate() {
        for (name, formula) in [
            ("_xlnm.Print_Area", &plan.print_area),
            ("_xlnm.Print_Titles", &plan.print_titles),
        ] {
            if let Some(f) = formula {
                out.push_str(&format!(
                    "<definedName name=\"{name}\" localSheetId=\"{i}\">{}</definedName>",
                    escape_text(f)
                ));
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

/// workbook.xml with `names` added to its `<definedNames>` (made if missing).
pub(crate) fn with_defined_names(workbook: &str, names: &str) -> String {
    let mut xml = workbook.to_string();
    if let Some(p) = xml.find("<definedNames>") {
        xml.insert_str(p + "<definedNames>".len(), names);
    } else if let Some(p) = xml.find("<definedNames/>") {
        xml.replace_range(
            p..p + "<definedNames/>".len(),
            &format!("<definedNames>{names}</definedNames>"),
        );
    } else {
        let block = format!("<definedNames>{names}</definedNames>");
        let _ = insert_before(
            &mut xml,
            &["<calcPr", "<oleSize", "<customWorkbookViews", "</workbook>"],
            &block,
        );
    }
    xml
}

/// IronCalc always writes `<definedNames>`, even with no names in it; the
/// schema needs at least one, so Excel reports an empty one as unreadable
/// content and repairs the file.
pub(crate) fn without_empty_defined_names(mut xml: String) -> String {
    let (open, close) = ("<definedNames>", "</definedNames>");
    if let (Some(start), Some(end)) = (xml.find(open), xml.find(close)) {
        if end > start && xml[start + open.len()..end].trim().is_empty() {
            xml.replace_range(start..end + close.len(), "");
        }
    }
    xml.replace("<definedNames/>", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_an_empty_defined_names_block() {
        let wb = "<workbook><sheets/><definedNames>\n  </definedNames><calcPr/></workbook>";
        assert_eq!(
            without_empty_defined_names(wb.into()),
            "<workbook><sheets/><calcPr/></workbook>"
        );
        let named = "<definedNames><definedName name=\"x\">A1</definedName></definedNames>";
        assert_eq!(without_empty_defined_names(named.into()), named);
    }
}
