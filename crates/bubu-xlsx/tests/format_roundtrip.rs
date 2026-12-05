//! Every formatting feature Bubu edits survives a save and reopen: cell
//! styles (font, colours, alignment, wrap, number formats, every border line
//! style), column widths, row heights, hidden rows and columns, merged cells,
//! frozen panes, tab colour and hidden sheets. Checked both for a new workbook
//! (no original file) and for a second save over a file Bubu wrote (fake data).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use bubu_engine::{Axis, Engine};
use bubu_model::{BorderLine, CellAddr, CellRange, HAlign, LineStyle, StylePatch, VAlign};

fn temp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("bubu-fmt-{tag}-{}-{n}.xlsx", std::process::id()))
}

const LINES: [LineStyle; 11] = [
    LineStyle::Thin,
    LineStyle::Medium,
    LineStyle::Thick,
    LineStyle::Double,
    LineStyle::Dotted,
    LineStyle::Dashed,
    LineStyle::MediumDashed,
    LineStyle::DashDot,
    LineStyle::MediumDashDot,
    LineStyle::MediumDashDotDot,
    LineStyle::SlantDashDot,
];

const H_ALIGNS: [HAlign; 8] = [
    HAlign::General,
    HAlign::Left,
    HAlign::Center,
    HAlign::Right,
    HAlign::Fill,
    HAlign::Justify,
    HAlign::CenterContinuous,
    HAlign::Distributed,
];

const V_ALIGNS: [VAlign; 5] = [
    VAlign::Top,
    VAlign::Center,
    VAlign::Bottom,
    VAlign::Justify,
    VAlign::Distributed,
];

const NUM_FMTS: [&str; 10] = [
    "#,##0",
    "#,##0.00",
    "0%",
    "0.00%",
    "dd/mm/yyyy",
    "hh:mm:ss",
    "#,##0;[Red](#,##0)",
    "_-* #,##0 \"₫\"_-;-* #,##0 \"₫\"_-;_-* \"-\" \"₫\"_-;_-@_-",
    "@",
    "0.000E+00",
];

fn style(e: &mut Engine, row: u32, col: u32, patch: StylePatch) {
    e.set_input(CellAddr::new(0, row, col), "1234.5").unwrap();
    e.apply_style(&[CellRange::new(0, row, col, row, col)], &patch)
        .unwrap();
}

fn line(style: LineStyle, color: Option<&str>) -> Option<Option<BorderLine>> {
    Some(Some(BorderLine {
        style,
        color: color.map(str::to_string),
    }))
}

/// A workbook using every formatting feature, on sheet 0 rows 1..; sheet 1 is hidden.
fn workbook() -> Engine {
    let mut e = Engine::new_empty().unwrap();
    style(
        &mut e,
        1,
        1,
        StylePatch {
            font_name: Some("Times New Roman".into()),
            font_size: Some(14.0),
            bold: Some(true),
            italic: Some(true),
            underline: Some(true),
            strike: Some(true),
            color: Some(Some("#C00000".into())),
            fill: Some(Some("#DDEBF7".into())),
            wrap: Some(true),
            ..Default::default()
        },
    );
    for (i, a) in H_ALIGNS.iter().enumerate() {
        style(
            &mut e,
            2,
            i as u32 + 1,
            StylePatch {
                h_align: Some(*a),
                ..Default::default()
            },
        );
    }
    for (i, a) in V_ALIGNS.iter().enumerate() {
        style(
            &mut e,
            3,
            i as u32 + 1,
            StylePatch {
                v_align: Some(*a),
                ..Default::default()
            },
        );
    }
    for (i, f) in NUM_FMTS.iter().enumerate() {
        style(
            &mut e,
            4,
            i as u32 + 1,
            StylePatch {
                num_fmt: Some((*f).into()),
                ..Default::default()
            },
        );
    }
    for (i, l) in LINES.iter().enumerate() {
        let color = (i % 2 == 0).then_some("#1F4E78");
        style(
            &mut e,
            5 + i as u32,
            2,
            StylePatch {
                border_left: line(*l, color),
                border_right: line(*l, color),
                border_top: line(*l, color),
                border_bottom: line(*l, color),
                ..Default::default()
            },
        );
    }
    e.set_column_width(0, 3, 25.5).unwrap();
    e.set_row_height(0, 20, 32.25, true).unwrap();
    e.set_hidden(0, Axis::Rows, 21, 22, true).unwrap();
    e.set_hidden(0, Axis::Columns, 12, 12, true).unwrap();
    e.set_input(CellAddr::new(0, 24, 1), "Tiêu đề gộp – dữ liệu giả")
        .unwrap();
    e.merge_cells(&CellRange::new(0, 24, 1, 25, 4), true).unwrap();
    e.set_frozen(0, 1, 2).unwrap();
    e.set_sheet_color(0, Some("#00B050")).unwrap();
    let hidden = e.add_sheet(0).unwrap();
    e.set_input(CellAddr::new(hidden, 1, 1), "ẩn").unwrap();
    e.set_sheet_hidden(hidden, true).unwrap();
    e.recalculate();
    e
}

/// Every non-default cell style on sheet 0, and the sheet layout and settings.
fn snapshot(e: &Engine) -> String {
    let mut out = String::new();
    for row in 1..=26 {
        for col in 1..=12 {
            let s = e.cell_style(CellAddr::new(0, row, col)).unwrap();
            out.push_str(&format!("{row},{col}: {s:?}\n"));
        }
    }
    let l = e.sheet_layout(0).unwrap();
    out.push_str(&format!(
        "columns {:?}\nrows {:?}\nmerged {:?}\n",
        l.columns, l.rows, l.merged
    ));
    out.push_str(&format!("frozen {:?}\n", e.frozen(0).unwrap()));
    for s in e.sheets() {
        out.push_str(&format!(
            "sheet {} hidden {} color {:?}\n",
            s.name, s.hidden, s.color
        ));
    }
    out
}

fn assert_same(before: &str, after: &str, what: &str) {
    for (b, a) in before.lines().zip(after.lines()) {
        assert_eq!(b, a, "{what}");
    }
    assert_eq!(before.lines().count(), after.lines().count(), "{what}");
}

#[test]
fn every_format_survives_save_and_reopen() {
    let e = workbook();
    let before = snapshot(&e);

    let first = temp("new");
    bubu_xlsx::save_workbook(&e, None, &first).unwrap();
    let reopened = bubu_xlsx::open_workbook(&first).unwrap();
    assert_same(&before, &snapshot(&reopened), "new workbook");

    // A second save over the file Bubu wrote, after an unrelated edit.
    let mut edited = reopened;
    edited.set_input(CellAddr::new(0, 30, 1), "sửa").unwrap();
    let second = temp("again");
    bubu_xlsx::save_workbook(&edited, Some(&first), &second).unwrap();
    let again = bubu_xlsx::open_workbook(&second).unwrap();
    assert_same(&before, &snapshot(&again), "saved again with the original");

    let _ = std::fs::remove_file(&first);
    let _ = std::fs::remove_file(&second);
}

#[test]
fn excel_border_styles_open_and_save_as_written() {
    use rust_xlsxwriter::{Format, FormatBorder, Workbook};
    let lines = [
        (FormatBorder::Thin, LineStyle::Thin),
        (FormatBorder::Medium, LineStyle::Medium),
        (FormatBorder::Dashed, LineStyle::Dashed),
        (FormatBorder::Dotted, LineStyle::Dotted),
        (FormatBorder::Thick, LineStyle::Thick),
        (FormatBorder::Double, LineStyle::Double),
        (FormatBorder::Hair, LineStyle::Hair),
        (FormatBorder::MediumDashed, LineStyle::MediumDashed),
        (FormatBorder::DashDot, LineStyle::DashDot),
        (FormatBorder::MediumDashDot, LineStyle::MediumDashDot),
        (FormatBorder::DashDotDot, LineStyle::DashDotDot),
        (FormatBorder::MediumDashDotDot, LineStyle::MediumDashDotDot),
        (FormatBorder::SlantDashDot, LineStyle::SlantDashDot),
    ];
    let src = temp("excel");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (i, (b, _)) in lines.iter().enumerate() {
        let f = Format::new().set_border(*b);
        ws.write_number_with_format(i as u32 * 2, 1, 1.0, &f).unwrap();
    }
    wb.save(&src).unwrap();

    let check = |e: &Engine, what: &str| {
        for (i, (_, want)) in lines.iter().enumerate() {
            let s = e.cell_style(CellAddr::new(0, i as u32 * 2 + 1, 2)).unwrap();
            for side in [
                &s.borders.left,
                &s.borders.right,
                &s.borders.top,
                &s.borders.bottom,
            ] {
                assert_eq!(side.as_ref().map(|l| l.style), Some(*want), "{what}: {want:?}");
            }
        }
    };
    let opened = bubu_xlsx::open_workbook(&src).unwrap();
    check(&opened, "opened");
    let saved = temp("excel-saved");
    bubu_xlsx::save_workbook(&opened, Some(&src), &saved).unwrap();
    check(&bubu_xlsx::open_workbook(&saved).unwrap(), "saved");
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&saved);
}
