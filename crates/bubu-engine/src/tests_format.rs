//! Formatting: styles, number display, merged cells, sizes.

use bubu_model::{BorderLine, CellAddr, CellRange, HAlign, LineStyle, StylePatch};

use crate::{Engine, FILL_MARK};

fn a(row: u32, col: u32) -> CellAddr {
    CellAddr::new(0, row, col)
}

#[test]
fn style_patch_keeps_other_fields() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "Tiền").unwrap();
    let r = CellRange::new(0, 1, 1, 2, 2);
    e.apply_style(
        &[r],
        &StylePatch {
            bold: Some(true),
            fill: Some(Some("FFFF00".into())),
            ..Default::default()
        },
    )
    .unwrap();
    e.apply_style(
        &[r],
        &StylePatch {
            italic: Some(true),
            h_align: Some(HAlign::Center),
            ..Default::default()
        },
    )
    .unwrap();
    let s = e.cell_style(a(2, 2)).unwrap();
    assert!(s.bold && s.italic);
    assert_eq!(s.fill.as_deref(), Some("#FFFF00"));
    assert_eq!(s.h_align, HAlign::Center);
    let line = BorderLine {
        style: LineStyle::Thin,
        color: Some("#000000".into()),
    };
    e.apply_style(
        &[r],
        &StylePatch {
            border_bottom: Some(Some(line.clone())),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e.cell_style(a(1, 1)).unwrap().borders.bottom, Some(line));
    assert!(e.cell_style(a(1, 1)).unwrap().bold);
    // Removing the fill.
    e.apply_style(
        &[r],
        &StylePatch {
            fill: Some(None),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e.cell_style(a(1, 1)).unwrap().fill, None);
}

#[test]
fn number_formats_display() {
    let mut e = Engine::new_empty().unwrap();
    let cases = [
        (
            "-1234.5",
            "#,##0.00;[Red](#,##0.00)",
            "(1,234.50)",
            Some("#FF0000"),
        ),
        ("1234.5", "#,##0.00;[Red](#,##0.00)", "1,234.50", None),
        ("4000000", "#,##0 \"₫\"", "4,000,000 ₫", None),
        ("0.125", "0.0%", "12.5%", None),
        ("45000", "dd/mm/yyyy", "15/03/2023", None),
    ];
    for (i, (input, fmt, text, color)) in cases.iter().enumerate() {
        let addr = a(i as u32 + 1, 1);
        e.set_input(addr, input).unwrap();
        e.apply_style(
            &[CellRange::new(0, addr.row, 1, addr.row, 1)],
            &StylePatch {
                num_fmt: Some(fmt.to_string()),
                ..Default::default()
            },
        )
        .unwrap();
        let d = e.cell_display(addr).unwrap();
        assert_eq!(d.text, *text, "{fmt}");
        assert_eq!(d.color.as_deref(), *color, "{fmt}");
    }
    // Accounting: the fill mark separates the left and right parts.
    let addr = a(10, 1);
    e.set_input(addr, "1500").unwrap();
    let acc = "_(* #,##0_);_(* (#,##0);_(* \"-\"_);_(@_)";
    e.apply_style(
        &[CellRange::new(0, 10, 1, 10, 1)],
        &StylePatch {
            num_fmt: Some(acc.into()),
            ..Default::default()
        },
    )
    .unwrap();
    let d = e.cell_display(addr).unwrap();
    assert!(d.text.contains(FILL_MARK), "{:?}", d.text);
    assert!(d.text.contains("1,500"));
    // Zero in the VND accounting format: a dash, no stray quote.
    e.set_input(addr, "0").unwrap();
    let vnd = "_-* #,##0 \"₫\"_-;-* #,##0 \"₫\"_-;_-* \"-\" \"₫\"_-;_-@_-";
    e.apply_style(
        &[CellRange::new(0, 10, 1, 10, 1)],
        &StylePatch {
            num_fmt: Some(vnd.into()),
            ..Default::default()
        },
    )
    .unwrap();
    let d = e.cell_display(addr).unwrap();
    assert_eq!(d.text.replace(FILL_MARK, "|").trim(), "|- ₫");
}

#[test]
fn merge_and_sizes() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(1, 1), "Tiêu đề").unwrap();
    e.set_input(a(1, 2), "mất").unwrap();
    e.merge_cells(&CellRange::new(0, 1, 1, 2, 3), false).unwrap();
    let l = e.sheet_layout(0).unwrap();
    assert_eq!(l.merged, vec![CellRange::new(0, 1, 1, 2, 3)]);
    e.unmerge_cells(&CellRange::new(0, 2, 2, 2, 2)).unwrap();
    assert!(e.sheet_layout(0).unwrap().merged.is_empty());

    e.set_column_width(0, 2, 20.0).unwrap();
    e.set_row_height(0, 3, 30.0, false).unwrap();
    let l = e.sheet_layout(0).unwrap();
    let col = l.columns.iter().find(|c| c.first <= 2 && c.last >= 2).unwrap();
    assert!((col.size - 20.0).abs() < 1e-9);
    let row = l.rows.iter().find(|r| r.first == 3).unwrap();
    assert!((row.size - 30.0).abs() < 1e-9 && !row.custom);
}

#[test]
fn bold_whole_row_applies_to_cells_typed_later() {
    let mut e = Engine::new_empty().unwrap();
    e.set_input(a(3, 1), "Tổng").unwrap();
    let row = CellRange::new(0, 3, 1, 3, crate::style::LAST_COL);
    let bold = StylePatch {
        bold: Some(true),
        ..Default::default()
    };
    e.apply_style(&[row], &bold).unwrap();
    assert!(e.cell_style(a(3, 1)).unwrap().bold);
    // A cell filled afterwards in that row is bold too; other rows are not.
    e.set_input(a(3, 7), "100").unwrap();
    assert!(e.cell_style(a(3, 7)).unwrap().bold);
    assert!(e.cell_style(a(3, 200)).unwrap().bold);
    assert!(!e.cell_style(a(4, 7)).unwrap().bold);
    // Undo: the typed cell, then the row formatting (one step).
    e.undo().unwrap();
    e.undo().unwrap();
    assert!(!e.cell_style(a(3, 200)).unwrap().bold);
    assert!(!e.cell_style(a(3, 1)).unwrap().bold);
}
