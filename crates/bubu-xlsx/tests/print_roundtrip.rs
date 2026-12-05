//! Page setup, print area and print titles: read from a file Excel-style,
//! kept when saving untouched, and written back when edited (fake data only).

use std::io::Read;
use std::path::PathBuf;

use bubu_model::{CellRange, Orientation, PageSetup, Paper, PrintTitles, Scaling};
use bubu_xlsx::{open_workbook, save_workbook};
use rust_xlsxwriter::Workbook;

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("bubu-print-{tag}-{}.xlsx", std::process::id()))
}

fn sample(path: &PathBuf) {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sổ cái").unwrap();
    for r in 0..60u32 {
        ws.write_string(r, 0, format!("Dòng {r}")).unwrap();
        ws.write_number(r, 1, r as f64 * 1000.0).unwrap();
    }
    ws.set_landscape();
    ws.set_paper_size(9);
    ws.set_print_fit_to_pages(1, 0);
    ws.set_margins(0.5, 0.5, 0.6, 0.6, 0.2, 0.2);
    ws.set_print_gridlines(true);
    ws.set_print_center_horizontally(true);
    ws.set_page_breaks(&[30]).unwrap();
    ws.set_footer("&CTrang &P / &N");
    ws.set_print_area(0, 0, 59, 1).unwrap();
    ws.set_repeat_rows(0, 1).unwrap();
    ws.set_repeat_columns(0, 0).unwrap();
    let other = wb.add_worksheet();
    other.write_string(0, 0, "x").unwrap();
    wb.save(path).unwrap();
}

fn part(path: &PathBuf, name: &str) -> String {
    let file = std::fs::File::open(path).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let mut s = String::new();
    zip.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

fn expected() -> PageSetup {
    PageSetup {
        paper: Paper::A4,
        orientation: Orientation::Landscape,
        scaling: Scaling::Fit { wide: 1, tall: 0 },
        gridlines: true,
        center_horizontally: true,
        row_breaks: vec![30],
        footer: "&CTrang &P / &N".into(),
        ..PageSetup::default()
    }
}

#[test]
fn reads_print_settings_and_keeps_them_when_saving() {
    let (src, out) = (temp("src"), temp("out"));
    sample(&src);
    let e = open_workbook(&src).unwrap();
    let setup = e.page_setup(0).unwrap();
    assert_eq!(setup.margins.left, 0.5);
    assert_eq!(setup.margins.header, 0.2);
    assert_eq!(
        PageSetup {
            margins: Default::default(),
            ..setup
        },
        expected()
    );
    assert_eq!(e.print_areas(0).unwrap(), vec![CellRange::new(0, 1, 1, 60, 2)]);
    assert_eq!(
        e.print_titles(0).unwrap(),
        PrintTitles {
            rows: Some((1, 2)),
            cols: Some((1, 1))
        }
    );
    assert_eq!(e.page_setup(1).unwrap(), PageSetup::default());

    save_workbook(&e, Some(&src), &out).unwrap();
    let again = open_workbook(&out).unwrap();
    assert_eq!(again.page_setup(0).unwrap(), e.page_setup(0).unwrap());
    assert_eq!(again.print_titles(0).unwrap(), e.print_titles(0).unwrap());
    assert_eq!(again.print_areas(0).unwrap(), e.print_areas(0).unwrap());
    // Titles with both rows and columns survive (IronCalc alone keeps only the columns).
    let wb = part(&out, "xl/workbook.xml");
    assert!(wb.contains("<definedName name=\"_xlnm.Print_Titles\" localSheetId=\"0\">'Sổ cái'!$A:$A,'Sổ cái'!$1:$2</definedName>"));
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&out);
}

#[test]
fn writes_an_edited_setup() {
    let (src, out) = (temp("edit-src"), temp("edit-out"));
    sample(&src);
    let mut e = open_workbook(&src).unwrap();
    let mut setup = e.page_setup(0).unwrap();
    setup.orientation = Orientation::Portrait;
    setup.paper = Paper::A3;
    setup.scaling = Scaling::Percent { percent: 85 };
    setup.gridlines = false;
    setup.center_vertically = true;
    setup.row_breaks = vec![20, 40];
    setup.col_breaks = vec![1];
    e.set_page_setup(0, setup.clone()).unwrap();
    e.set_print_areas(0, vec![]).unwrap();
    e.set_print_titles(
        0,
        PrintTitles {
            rows: Some((1, 1)),
            cols: None,
        },
    )
    .unwrap();
    // A new sheet with its own setup.
    let added = e.add_sheet(1).unwrap();
    let fit = PageSetup {
        orientation: Orientation::Landscape,
        scaling: Scaling::Fit { wide: 1, tall: 1 },
        ..Default::default()
    };
    e.set_page_setup(added, fit.clone()).unwrap();
    save_workbook(&e, Some(&src), &out).unwrap();

    let again = open_workbook(&out).unwrap();
    assert_eq!(again.page_setup(0).unwrap(), setup);
    assert!(again.print_areas(0).unwrap().is_empty());
    assert_eq!(
        again.print_titles(0).unwrap(),
        PrintTitles {
            rows: Some((1, 1)),
            cols: None
        }
    );
    assert_eq!(again.page_setup(added).unwrap(), fit);
    let sheet = part(&out, "xl/worksheets/sheet1.xml");
    // Elements in schema order.
    let order = [
        "<printOptions",
        "<pageMargins",
        "<pageSetup",
        "<headerFooter",
        "<rowBreaks",
        "<colBreaks",
    ];
    let at: Vec<usize> = order
        .iter()
        .map(|t| sheet.find(t).unwrap_or_else(|| panic!("{t}")))
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{at:?}");
    assert!(!sheet.contains("fitToPage=\"1\""));
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&out);
}

#[test]
fn header_and_footer_edits_are_saved_and_the_default_applies_without_one() {
    let src = temp("hf");
    sample(&src);
    let mut e = open_workbook(&src).unwrap();
    // The file's footer on sheet 0; sheet 1 has none, so it gets the default.
    assert_eq!(e.page_setup(0).unwrap().footer, "&CTrang &P / &N");
    assert_eq!(e.page_setup(1).unwrap().footer, bubu_model::DEFAULT_FOOTER);

    let mut s0 = e.page_setup(0).unwrap();
    s0.header = "&LSổ cái & công nợ".into();
    s0.footer = "&RTrang &P".into();
    e.set_page_setup(0, s0).unwrap();
    let mut s1 = e.page_setup(1).unwrap();
    s1.footer.clear();
    e.set_page_setup(1, s1).unwrap();

    let out = temp("hf-saved");
    save_workbook(&e, Some(&src), &out).unwrap();
    let again = open_workbook(&out).unwrap();
    let s0 = again.page_setup(0).unwrap();
    assert_eq!(
        (s0.header.as_str(), s0.footer.as_str()),
        ("&LSổ cái & công nợ", "&RTrang &P")
    );
    // A cleared footer stays cleared.
    assert_eq!(again.page_setup(1).unwrap().footer, "");
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&out);
}
