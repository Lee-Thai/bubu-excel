//! Counts xlsx features (XML elements and package parts) without reading any
//! cell content, so a round trip can be checked on real files without exposing
//! their data: only names of features and counts come out.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Feature name -> count, in a stable order.
pub type FeatureCounts = BTreeMap<&'static str, usize>;

/// Elements counted inside worksheet XML.
const SHEET_ELEMENTS: &[(&str, &str)] = &[
    ("merged cells", "<mergeCell "),
    ("column ranges", "<col "),
    ("rows with custom height", "customHeight=\"1\""),
    ("hidden rows/columns", "hidden=\"1\""),
    ("conditional formatting", "<conditionalFormatting"),
    ("data validation", "<dataValidation "),
    ("hyperlinks", "<hyperlink "),
    ("frozen panes", "<pane "),
    ("autofilter", "<autoFilter"),
    ("page setup", "<pageSetup"),
    ("page margins", "<pageMargins"),
    ("sheet default column width", "defaultColWidth="),
    ("sheet default row height", "defaultRowHeight="),
    ("tab colours", "<tabColor"),
    ("fit to page", "fitToPage=\"1\""),
    ("print options", "<printOptions"),
    ("header/footer", "<headerFooter"),
    ("sheet protection", "<sheetProtection"),
    ("drawings (images, charts)", "<drawing "),
    ("comments", "<legacyDrawing "),
    ("tables", "<tablePart "),
];

/// Elements counted inside xl/styles.xml.
const STYLE_ELEMENTS: &[(&str, &str)] = &[
    ("custom number formats", "<numFmt "),
    ("fonts", "<font>"),
    ("fonts", "<font "),
    ("fills", "<fill>"),
    ("fills", "<fill "),
    ("borders", "<border>"),
    ("borders", "<border "),
];

/// Package parts grouped by kind (path prefix).
const PARTS: &[(&str, &str)] = &[
    ("worksheets", "xl/worksheets/sheet"),
    ("drawing parts", "xl/drawings/"),
    ("media (images)", "xl/media/"),
    ("charts", "xl/charts/"),
    ("comment parts", "xl/comments"),
    ("tables", "xl/tables/"),
    ("external links", "xl/externalLinks/"),
    ("pivot tables", "xl/pivotTables/"),
    ("printer settings", "xl/printerSettings/"),
    ("VBA macros", "xl/vbaProject"),
];

/// Defined names counted in xl/workbook.xml.
const WORKBOOK_ELEMENTS: &[(&str, &str)] = &[
    ("defined names", "<definedName "),
    ("hidden sheets", "state=\"hidden\""),
    ("very hidden sheets", "state=\"veryHidden\""),
];

fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

/// Counts the features of the xlsx package at `path`.
pub fn package_features(path: &Path) -> Result<FeatureCounts, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut out = FeatureCounts::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        for (label, prefix) in PARTS {
            if name.starts_with(prefix) {
                *out.entry(label).or_default() += 1;
            }
        }
        let elements = if name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml") {
            SHEET_ELEMENTS
        } else if name == "xl/styles.xml" {
            STYLE_ELEMENTS
        } else if name == "xl/workbook.xml" {
            WORKBOOK_ELEMENTS
        } else {
            continue;
        };
        let mut xml = String::new();
        entry.read_to_string(&mut xml).map_err(|e| e.to_string())?;
        for (label, needle) in elements {
            *out.entry(label).or_default() += count(&xml, needle);
        }
    }
    out.retain(|_, n| *n > 0);
    Ok(out)
}

/// Parts of the file at `path` that Bubu cannot keep, so saving over the file
/// drops them: "charts", "images", "comments", "tables", "pivotTables",
/// "externalLinks", "macros", "protection". The UI names them in Vietnamese.
pub fn unsupported_parts(path: &Path) -> Result<Vec<&'static str>, String> {
    let f = package_features(path)?;
    let has = |k: &str| f.contains_key(k);
    let checks = [
        ("charts", has("charts")),
        // A drawing with no chart holds pictures or shapes.
        (
            "images",
            has("media (images)") || (has("drawings (images, charts)") && !has("charts")),
        ),
        ("comments", has("comment parts") || has("comments")),
        ("tables", has("tables")),
        ("pivotTables", has("pivot tables")),
        ("externalLinks", has("external links")),
        ("macros", has("VBA macros")),
        ("protection", has("sheet protection")),
    ];
    Ok(checks.into_iter().filter(|(_, on)| *on).map(|(k, _)| k).collect())
}
