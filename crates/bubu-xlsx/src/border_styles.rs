//! Border line styles as the file has them. IronCalc reads only lowercase
//! names it knows, so Excel's `dotted`, `hair`, `dashed`, `mediumDashed`,
//! `slantDashDot`... came back as thin. The styles are read again from
//! xl/styles.xml and put over IronCalc's, border by border.

use std::io::{Cursor, Read};

use bubu_engine::Engine;
use bubu_model::LineStyle;

/// Line styles of each `<border>` (left, right, top, bottom), indexed like
/// IronCalc's list: one entry per child node of `<borders>`, as IronCalc
/// counts them.
pub(crate) fn read_border_styles(bytes: &[u8]) -> Result<Vec<[Option<LineStyle>; 4]>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut xml = String::new();
    match zip.by_name("xl/styles.xml") {
        Ok(mut f) => {
            f.read_to_string(&mut xml).map_err(|e| e.to_string())?;
        }
        Err(_) => return Ok(Vec::new()),
    }
    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
    let Some(borders) = doc.root_element().children().find(|n| n.has_tag_name("borders")) else {
        return Ok(Vec::new());
    };
    let side = |border: roxmltree::Node, name: &str| {
        let nodes: Vec<_> = border.children().filter(|n| n.has_tag_name(name)).collect();
        match nodes.as_slice() {
            [one] => one.attribute("style").and_then(LineStyle::from_xlsx),
            _ => None,
        }
    };
    Ok(borders
        .children()
        .map(|b| {
            [
                side(b, "left"),
                side(b, "right"),
                side(b, "top"),
                side(b, "bottom"),
            ]
        })
        .collect())
}

/// Corrects the border styles of a workbook just opened from `bytes`.
pub fn load_border_styles(engine: &mut Engine, bytes: &[u8]) -> Result<(), String> {
    let styles = read_border_styles(bytes)?;
    engine.load_border_styles(&styles);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn package(styles: &str) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
        out.start_file("xl/styles.xml", zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(styles.as_bytes()).unwrap();
        out.finish().unwrap().into_inner()
    }

    #[test]
    fn reads_excel_names_in_ironcalc_order() {
        let xml = r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><borders count="3">
<border><left/><right/><top/><bottom/><diagonal/></border><border><left style="hair"/><right style="mediumDashed"><color rgb="FF000000"/></right><top style="dotted"/><bottom style="slantDashDot"/><diagonal/></border><border><left style="none"/><right/><top style="dashDotDot"/><bottom style="weird"/><diagonal/></border></borders></styleSheet>"#;
        let got = read_border_styles(&package(xml)).unwrap();
        // The line break after <borders> is a child node too, as IronCalc counts it.
        assert_eq!(got.len(), 4);
        assert_eq!(got[0], [None; 4]);
        assert_eq!(got[1], [None; 4]);
        assert_eq!(
            got[2],
            [
                Some(LineStyle::Hair),
                Some(LineStyle::MediumDashed),
                Some(LineStyle::Dotted),
                Some(LineStyle::SlantDashDot)
            ]
        );
        assert_eq!(got[3], [None, None, Some(LineStyle::DashDotDot), None]);
    }
}
