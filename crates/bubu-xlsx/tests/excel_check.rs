//! The self-check against the values Excel saved skips cells that depend on
//! the date, even nested deep in a formula (fake data only).

use rust_xlsxwriter::{Formula, Workbook};

#[test]
fn date_formulas_are_not_reported_as_mismatches() {
    let path = std::env::temp_dir().join(format!("bubu-check-{}.xlsx", std::process::id()));
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for r in 1..=12u32 {
        ws.write_string(r, 1, format!("Tháng {r}")).unwrap();
    }
    // Saved results Excel would have computed in some other month.
    ws.write_formula(
        0,
        0,
        Formula::new("=INDEX(B2:B13,MONTH(TODAY()))").set_result("Tháng 99"),
    )
    .unwrap();
    ws.write_formula(0, 2, Formula::new("=A1&\" năm nay\"").set_result("cũ"))
        .unwrap();
    ws.write_formula(0, 3, Formula::new("=1+1").set_result("2"))
        .unwrap();
    wb.save(&path).unwrap();

    let mut e = bubu_xlsx::open_workbook(&path).unwrap();
    let saved = e.saved_formula_values().unwrap();
    e.recalculate();
    let found = e.compare_with_saved(&saved).unwrap();
    assert!(found.is_empty(), "{found:?}");
    let _ = std::fs::remove_file(&path);
}
