//! PDF pages from a fake ledger: page count follows the page setup, and the
//! Vietnamese text is embedded with a font (fake data only).

use bubu_engine::Engine;
use bubu_export::{page_count, page_count_with, pdf, PdfSheet, PrintSettings, SheetDefaults};
use bubu_model::{CellAddr, CellRange, Orientation, PageSetup, PrintTitles, Scaling, StylePatch};

fn ledger(rows: u32, cols: u32) -> Engine {
    let mut e = Engine::new_empty().unwrap();
    for c in 1..=cols {
        e.set_input(CellAddr::new(0, 1, c), &format!("Cột {c} – Diễn giải"))
            .unwrap();
    }
    for r in 2..=rows {
        e.set_input(CellAddr::new(0, r, 1), &format!("Thanh toán tiền điện tháng {r}"))
            .unwrap();
        for c in 2..=cols {
            e.set_input(CellAddr::new(0, r, c), &format!("{}", r * 1000 + c))
                .unwrap();
        }
    }
    let patch = StylePatch {
        num_fmt: Some("_(* #,##0_);_(* (#,##0);_(* \"-\"_);_(@_)".into()),
        ..Default::default()
    };
    e.apply_style(&[CellRange::new(0, 2, 2, rows, cols)], &patch)
        .unwrap();
    e.recalculate();
    e
}

fn sheet() -> [PdfSheet; 1] {
    [PdfSheet {
        sheet: 0,
        defaults: SheetDefaults::default(),
    }]
}

#[test]
fn ledger_fits_one_landscape_a4_page() {
    let mut e = ledger(40, 14);
    assert!(page_count(&e, &sheet()).unwrap() > 1);
    let setup = PageSetup {
        orientation: Orientation::Landscape,
        scaling: Scaling::Fit { wide: 1, tall: 1 },
        footer: "&CTrang &P / &N".into(),
        ..Default::default()
    };
    e.set_page_setup(0, setup).unwrap();
    let out = pdf(&e, &sheet(), "so-cai.xlsx").unwrap();
    assert_eq!(out.pages, 1);
    let text = String::from_utf8_lossy(&out.bytes);
    assert!(text.starts_with("%PDF-"));
    // Landscape A4 media box and an embedded font.
    assert!(
        text.contains("841.88") || text.contains("841.89"),
        "landscape A4 width"
    );
    assert!(text.contains("/FontFile"), "font embedded");
    assert!(text.contains("/ToUnicode"), "text can be copied");
}

#[test]
fn print_area_and_titles_change_the_pages() {
    let mut e = ledger(200, 3);
    let all = page_count(&e, &sheet()).unwrap();
    assert!(all >= 4, "{all}");
    e.set_print_areas(0, vec![CellRange::new(0, 1, 1, 30, 3)])
        .unwrap();
    assert_eq!(page_count(&e, &sheet()).unwrap(), 1);
    e.set_print_areas(0, vec![]).unwrap();
    e.set_print_titles(
        0,
        PrintTitles {
            rows: Some((1, 1)),
            cols: None,
        },
    )
    .unwrap();
    assert!(page_count(&e, &sheet()).unwrap() >= all);
    e.insert_page_break(0, 11, 1).unwrap();
    assert!(page_count(&e, &sheet()).unwrap() > all);
}

#[test]
fn an_empty_sheet_has_nothing_to_print() {
    let e = Engine::new_empty().unwrap();
    assert!(pdf(&e, &sheet(), "x.xlsx").is_err());
}

#[test]
fn counts_pages_for_settings_not_yet_applied() {
    let e = ledger(40, 14);
    let before = page_count(&e, &sheet()).unwrap();
    assert!(before > 1);
    let settings = PrintSettings {
        setup: PageSetup {
            orientation: Orientation::Landscape,
            scaling: Scaling::Fit { wide: 1, tall: 1 },
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(page_count_with(&e, &sheet()[0], settings).unwrap(), 1);
    // The workbook's own settings are untouched.
    assert_eq!(page_count(&e, &sheet()).unwrap(), before);
    assert!(!e.page_setup_edited(0));
}
