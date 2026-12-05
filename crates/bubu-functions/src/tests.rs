//! Every case of every group against the engine.

use std::collections::BTreeSet;

use bubu_model::CellAddr;

use crate::dynamic::{evaluate_spills, spill_cells, SPILLS};
use crate::{evaluate, function_names, groups, matches, shown, FORMULA_COLUMN};

#[test]
fn engine_gives_excel_results() {
    let cases: Vec<_> = groups()
        .into_iter()
        .flat_map(|(g, cs)| cs.iter().map(move |c| (g, c)))
        .collect();
    let formulas: Vec<&str> = cases.iter().map(|(_, c)| c.formula).collect();
    let engine = evaluate(&formulas);
    let mut wrong = Vec::new();
    for (i, (group, case)) in cases.iter().enumerate() {
        let value = engine
            .value(CellAddr::new(0, i as u32 + 1, FORMULA_COLUMN))
            .unwrap();
        if !matches(case.excel, &value) {
            wrong.push(format!(
                "[{group}] {}: {} (Excel: {})",
                case.formula,
                shown(&value),
                case.excel
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} cases differ from Excel:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Sprint 6 asks for about 300 functions with a test.
#[test]
fn about_300_functions_are_tested() {
    let names: BTreeSet<String> = groups()
        .into_iter()
        .flat_map(|(_, cs)| cs.iter())
        .flat_map(|c| function_names(c.formula))
        .collect();
    eprintln!("{} functions tested", names.len());
    assert!(names.len() >= 300, "only {} functions", names.len());
}

/// Whole spilled ranges match Excel, and spill no further.
#[test]
fn spills_give_excel_results() {
    let engine = evaluate_spills();
    let mut wrong = Vec::new();
    for (i, spill) in SPILLS.iter().enumerate() {
        for (row, col, excel) in spill_cells(i) {
            let value = engine.value(CellAddr::new(0, row, col)).unwrap();
            if !matches(excel, &value) {
                wrong.push(format!(
                    "{} at R{row}C{col}: {} (Excel: {excel:?})",
                    spill.formula,
                    shown(&value)
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} spilled cells differ from Excel:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
