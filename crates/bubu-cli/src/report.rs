//! Prints comparison results. By default never prints cell values or sheet names.

use std::collections::{BTreeMap, HashSet};

use bubu_model::{CellAddr, CellValue};

use crate::diff::{Diff, DiffKind};
use crate::Options;

pub fn sheet_label(addr: &CellAddr, names: &[String], opts: &Options) -> String {
    match names.get(addr.sheet as usize) {
        Some(name) if opts.show_values => format!("'{name}'"),
        _ => format!("Sheet#{}", addr.sheet + 1),
    }
}

fn show(v: &CellValue) -> String {
    match v {
        CellValue::Empty => "(trống)".into(),
        CellValue::Number(n) => n.to_string(),
        CellValue::Text(s) => format!("{s:?}"),
        CellValue::Bool(b) => b.to_string().to_uppercase(),
        CellValue::Error(e) => e.code().into(),
    }
}

/// Prints a summary and the list of differing cells. `left`/`right` name the two sources.
pub fn print_diffs(
    diffs: &[Diff],
    formula_cells: &HashSet<CellAddr>,
    functions_of: &dyn Fn(CellAddr) -> Vec<String>,
    names: &[String],
    left: &str,
    right: &str,
    opts: &Options,
) {
    let in_formulas = diffs.iter().filter(|d| formula_cells.contains(&d.addr)).count();
    println!("Ô lệch ({left} so với {right}): {}", diffs.len());
    println!(
        "  trong ô công thức: {in_formulas}, ô hằng: {}",
        diffs.len() - in_formulas
    );

    let mut by_kind: BTreeMap<DiffKind, usize> = BTreeMap::new();
    let mut by_sheet: BTreeMap<u32, usize> = BTreeMap::new();
    for d in diffs {
        *by_kind.entry(d.kind).or_default() += 1;
        *by_sheet.entry(d.addr.sheet).or_default() += 1;
    }
    for (k, n) in &by_kind {
        println!("  {}: {n}", k.label());
    }
    for (s, n) in &by_sheet {
        let label = sheet_label(&CellAddr::new(*s, 1, 1), names, opts);
        println!("  {label}: {n}");
    }

    for d in diffs.iter().take(opts.limit) {
        let f = if formula_cells.contains(&d.addr) {
            let names = functions_of(d.addr);
            if names.is_empty() {
                "công thức".to_string()
            } else {
                format!("công thức: {}", names.join(","))
            }
        } else {
            "hằng".to_string()
        };
        let sheet = sheet_label(&d.addr, names, opts);
        if opts.show_values {
            println!(
                "  {sheet}!{} [{f}] {}: {left}={} | {right}={}",
                d.addr.a1(),
                d.kind.label(),
                show(&d.left),
                show(&d.right)
            );
        } else {
            println!(
                "  {sheet}!{} [{f}] {}: {left} là {}, {right} là {}",
                d.addr.a1(),
                d.kind.label(),
                d.left.kind(),
                d.right.kind()
            );
        }
    }
    if diffs.len() > opts.limit {
        println!(
            "  ... còn {} ô (tăng --limit để xem thêm)",
            diffs.len() - opts.limit
        );
    }
}
