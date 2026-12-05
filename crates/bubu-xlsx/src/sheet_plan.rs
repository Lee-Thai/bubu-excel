//! What the save changes in each worksheet besides putting back the dropped
//! settings: the tab colour and the AutoFilter (IronCalc writes neither).

use bubu_model::Validation;

use crate::autofilter::{filter_xml, FilterPlan};
use crate::restore::{Copied, Slot, COPIED};
use crate::validations::validations_xml;

/// One worksheet of the saved file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SheetPlan {
    /// Name in the saved file.
    pub name: String,
    /// Name in the original file, None for a sheet added since.
    pub original: Option<String>,
    /// Tab colour "#RRGGBB", None for no colour.
    pub tab_color: Option<String>,
    /// AutoFilter, None for none (the original file's one is not copied).
    pub auto_filter: Option<FilterPlan>,
    /// Data validation rules (the original file's ones are not copied).
    pub validations: Vec<Validation>,
}

fn index_of(element: &str) -> usize {
    COPIED
        .iter()
        .position(|(n, _)| *n == element)
        .expect("element is in COPIED")
}

/// Removes `<tabColor .../>` from a serialised `sheetPr`.
fn without_tab_color(xml: &str) -> String {
    match xml.find("<tabColor") {
        Some(start) => match xml[start..].find("/>") {
            Some(end) => format!("{}{}", &xml[..start], &xml[start + end + 2..]),
            None => xml.to_string(),
        },
        None => xml.to_string(),
    }
}

/// `sheetPr` with the tab colour set (first child, as the schema wants) or removed.
fn with_tab_color(sheet_pr: Option<&str>, color: Option<&str>) -> Option<String> {
    let base = without_tab_color(sheet_pr.unwrap_or("<sheetPr/>"));
    let Some(color) = color else {
        // Nothing left worth writing for a sheetPr we made up.
        return sheet_pr.map(|_| base);
    };
    let tag = format!(
        "<tabColor rgb=\"FF{}\"/>",
        color.trim_start_matches('#').to_uppercase()
    );
    let open_end = base.find('>')?;
    Some(if base[..open_end].ends_with('/') {
        format!("{}>{tag}</sheetPr>", &base[..open_end - 1])
    } else {
        format!("{}{tag}{}", &base[..=open_end], &base[open_end + 1..])
    })
}

/// Applies the plan to the elements copied from the original sheet.
pub(crate) fn apply_plan(copied: &mut Copied, plan: &SheetPlan) {
    let i = index_of("sheetPr");
    let pos = copied.iter().position(|(_, idx, _)| *idx == i);
    let current = pos.map(|p| copied[p].2.clone());
    match (with_tab_color(current.as_deref(), plan.tab_color.as_deref()), pos) {
        (Some(xml), Some(p)) => copied[p].2 = xml,
        (Some(xml), None) => copied.insert(0, (Slot::Start, i, xml)),
        (None, Some(p)) => {
            copied.remove(p);
        }
        (None, None) => {}
    }
    let f = index_of("autoFilter");
    copied.retain(|(_, idx, _)| *idx != f);
    if let Some(plan) = &plan.auto_filter {
        copied.push((Slot::AfterData, f, filter_xml(plan)));
    }
    let v = index_of("dataValidations");
    copied.retain(|(_, idx, _)| *idx != v);
    if let Some(xml) = validations_xml(&plan.validations) {
        copied.push((Slot::Validations, v, xml));
    }
    copied.sort_by_key(|(_, idx, _)| *idx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_replaces_and_removes_the_tab_colour() {
        assert_eq!(
            with_tab_color(None, Some("#ff0000")).as_deref(),
            Some("<sheetPr><tabColor rgb=\"FFFF0000\"/></sheetPr>")
        );
        assert_eq!(
            with_tab_color(Some("<sheetPr codeName=\"S\"><tabColor rgb=\"FF00FF00\"/><pageSetUpPr fitToPage=\"1\"/></sheetPr>"), Some("#0000FF")).as_deref(),
            Some("<sheetPr codeName=\"S\"><tabColor rgb=\"FF0000FF\"/><pageSetUpPr fitToPage=\"1\"/></sheetPr>")
        );
        assert_eq!(
            with_tab_color(Some("<sheetPr><tabColor rgb=\"FF00FF00\"/></sheetPr>"), None).as_deref(),
            Some("<sheetPr></sheetPr>")
        );
        assert_eq!(with_tab_color(None, None), None);
        assert_eq!(
            with_tab_color(Some("<sheetPr filterMode=\"1\"/>"), Some("#123456")).as_deref(),
            Some("<sheetPr filterMode=\"1\"><tabColor rgb=\"FF123456\"/></sheetPr>")
        );
    }
}
