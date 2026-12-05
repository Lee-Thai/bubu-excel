use bubu_model::{Orientation, PageSetup, Paper, Scaling};

use super::*;

#[test]
fn reads_a_worksheet_setup() {
    let xml = r#"<worksheet><sheetPr><tabColor rgb="FF00FF00"/><pageSetUpPr fitToPage="1"/></sheetPr>
        <sheetData/><printOptions gridLines="1" horizontalCentered="1"/>
        <pageMargins left="0.25" right="0.25" top="0.75" bottom="0.75" header="0.3" footer="0.3"/>
        <pageSetup paperSize="9" orientation="landscape" fitToHeight="0" r:id="rId1"/>
        <headerFooter><oddFooter>&amp;CTrang &amp;P</oddFooter></headerFooter>
        <rowBreaks count="1" manualBreakCount="1"><brk id="40" max="16383" man="1"/></rowBreaks></worksheet>"#;
    let s = read_page_setup(xml).unwrap().unwrap();
    assert_eq!(s.paper, Paper::A4);
    assert_eq!(s.orientation, Orientation::Landscape);
    assert_eq!(s.scaling, Scaling::Fit { wide: 1, tall: 0 });
    assert!(s.gridlines && s.center_horizontally && !s.center_vertically);
    assert_eq!(s.margins.left, 0.25);
    assert_eq!(s.footer, "&CTrang &P");
    assert_eq!(s.row_breaks, vec![40]);
    assert_eq!(
        read_page_setup("<worksheet><sheetData/></worksheet>").unwrap(),
        None
    );
    // No headerFooter: the default footer; an empty one: no footer.
    let margins =
        r#"<pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/>"#;
    let s = read_page_setup(&format!("<worksheet>{margins}</worksheet>"))
        .unwrap()
        .unwrap();
    assert_eq!(s.footer, bubu_model::DEFAULT_FOOTER);
    let s = read_page_setup(&format!("<worksheet>{margins}<headerFooter/></worksheet>"))
        .unwrap()
        .unwrap();
    assert_eq!((s.header.as_str(), s.footer.as_str()), ("", ""));
}

#[test]
fn keeps_or_rewrites_the_header_footer() {
    let original = r#"<headerFooter differentFirst="1"><oddFooter>&amp;CTrang &amp;P</oddFooter><firstFooter>&amp;CBìa</firstFooter></headerFooter>"#;
    let mut setup = PageSetup {
        footer: "&CTrang &P".into(),
        ..Default::default()
    };
    let hf = |s: &PageSetup| page_elements(s, None, Some(original))[3].1.clone().unwrap();
    assert_eq!(hf(&setup), original);
    setup.header = "&LSổ <chi tiết>".into();
    assert_eq!(
        hf(&setup),
        "<headerFooter><oddHeader>&amp;LSổ &lt;chi tiết&gt;</oddHeader><oddFooter>&amp;CTrang &amp;P</oddFooter></headerFooter>"
    );
    setup.header.clear();
    setup.footer.clear();
    assert_eq!(hf(&setup), "<headerFooter/>");
}

#[test]
fn writes_page_setup_keeping_unknown_attributes() {
    let setup = PageSetup {
        orientation: Orientation::Landscape,
        scaling: Scaling::Fit { wide: 1, tall: 1 },
        ..Default::default()
    };
    let tag = page_setup_tag(
        &setup,
        Some(r#"<pageSetup paperSize="8" scale="80" copies="2"/>"#),
    );
    assert_eq!(
        tag,
        r#"<pageSetup copies="2" paperSize="9" fitToWidth="1" fitToHeight="1" orientation="landscape"/>"#
    );
    let elements = page_elements(&setup, None, None);
    assert_eq!(elements[0], ("printOptions", None));
    assert_eq!(
        elements[3],
        (
            "headerFooter",
            Some("<headerFooter><oddFooter>&amp;CTrang &amp;P / &amp;N</oddFooter></headerFooter>".into())
        )
    );
    assert_eq!(elements[4], ("rowBreaks", None));
}

#[test]
fn sets_and_clears_fit_to_page() {
    assert_eq!(
        with_fit_to_page(None, true).as_deref(),
        Some(r#"<sheetPr><pageSetUpPr fitToPage="1"/></sheetPr>"#)
    );
    assert_eq!(with_fit_to_page(None, false), None);
    assert_eq!(
        with_fit_to_page(Some(r#"<sheetPr><tabColor rgb="FF0000FF"/></sheetPr>"#), true).as_deref(),
        Some(r#"<sheetPr><tabColor rgb="FF0000FF"/><pageSetUpPr fitToPage="1"/></sheetPr>"#)
    );
    assert_eq!(
        with_fit_to_page(
            Some(r#"<sheetPr><pageSetUpPr fitToPage="1" autoPageBreaks="0"/></sheetPr>"#),
            false
        )
        .as_deref(),
        Some(r#"<sheetPr><pageSetUpPr autoPageBreaks="0"/></sheetPr>"#)
    );
}

#[test]
fn reads_defined_names() {
    let wb = r#"<workbook><definedNames><definedName name="_xlnm.Print_Titles" localSheetId="1">'A &amp; B'!$1:$2</definedName><definedName name="Rate">Sheet1!$A$1</definedName></definedNames></workbook>"#;
    assert_eq!(
        read_defined_names(wb).unwrap(),
        vec![
            (
                Some(1),
                "_xlnm.Print_Titles".to_string(),
                "'A & B'!$1:$2".to_string()
            ),
            (None, "Rate".to_string(), "Sheet1!$A$1".to_string()),
        ]
    );
}
