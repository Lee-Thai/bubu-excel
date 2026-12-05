//! `bubu-cli recalc`: measures incremental recalculation on a real file and checks it gives
//! the same results as a full recalculation. Prints only summary numbers and cell addresses.

use std::time::Instant;

use bubu_engine::{Engine, Recalc};
use bubu_model::{CellAddr, CellValue};

use crate::Options;

/// Number of test edits, spread evenly over numeric non-formula cells.
const EDITS: usize = 20;

/// Cell address with the sheet as an index (never prints sheet names).
fn label(a: CellAddr) -> String {
    format!("Sheet#{}!{}", a.sheet + 1, a.a1())
}

fn values(engine: &Engine, cells: &[CellAddr]) -> Result<Vec<CellValue>, String> {
    cells
        .iter()
        .map(|&a| engine.value(a).map_err(|e| e.to_string()))
        .collect()
}

pub fn run(opts: &Options) -> Result<bool, String> {
    let mut engine = Engine::open_xlsx(&opts.file).map_err(|e| e.to_string())?;
    let saved = engine.saved_formula_values().map_err(|e| e.to_string())?;
    let t = Instant::now();
    engine.recalculate();
    let full_ms = t.elapsed().as_millis();
    // Same as the app on open: compare with the values Excel saved (skipping date/time and random cells).
    let check = engine.compare_with_saved(&saved).map_err(|e| e.to_string())?;
    println!("Tự kiểm khi mở (so với Excel lưu sẵn): {} ô lệch", check.len());
    for m in check.iter().take(opts.limit) {
        println!("  {}", label(m.addr));
    }
    let t = Instant::now();
    let formulas = engine.formula_count();
    let graph_ms = t.elapsed().as_millis();

    let cells = engine.cells();
    let mut candidates = Vec::new();
    for &a in &cells {
        let is_formula = engine.formula(a).map_err(|e| e.to_string())?.is_some();
        if !is_formula
            && engine.spill_formula(a).is_none()
            && matches!(engine.value(a).map_err(|e| e.to_string())?, CellValue::Number(_))
        {
            candidates.push(a);
        }
    }
    let step = (candidates.len() / EDITS).max(1);
    let picks: Vec<CellAddr> = candidates.iter().step_by(step).take(EDITS).copied().collect();

    println!("Tính lại toàn bộ: {full_ms} ms; dựng đồ thị {formulas} công thức: {graph_ms} ms");
    let (mut times, mut sizes, mut full_fallbacks, mut mismatches) = (Vec::new(), Vec::new(), 0, 0);
    for addr in picks {
        let original = engine.input_text(addr).map_err(|e| e.to_string())?;
        let CellValue::Number(n) = engine.value(addr).map_err(|e| e.to_string())? else {
            continue;
        };
        engine
            .set_input(addr, &(n + 1.0).to_string())
            .map_err(|e| e.to_string())?;
        let t = Instant::now();
        match engine.recalculate_changed() {
            Recalc::Partial(k) => sizes.push(k),
            Recalc::Full => full_fallbacks += 1,
            Recalc::Nothing => {}
        }
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        let partial = values(&engine, &cells)?;
        engine.recalculate();
        for (i, v) in values(&engine, &cells)?.into_iter().enumerate() {
            if v != partial[i] {
                mismatches += 1;
                if mismatches <= opts.limit {
                    println!("  lệch sau khi sửa {}: ô {}", label(addr), label(cells[i]));
                }
            }
        }
        engine.set_input(addr, &original).map_err(|e| e.to_string())?;
        engine.recalculate();
    }
    times.sort_by(f64::total_cmp);
    let median = times.get(times.len() / 2).copied().unwrap_or(0.0);
    let max = times.last().copied().unwrap_or(0.0);
    println!(
        "Sửa thử {} ô: tính lại một phần trung vị {median:.1} ms, lâu nhất {max:.1} ms",
        times.len()
    );
    println!(
        "Số ô công thức tính lại mỗi lần: trung bình {}, nhiều nhất {}; phải tính toàn bộ: {full_fallbacks} lần",
        sizes.iter().sum::<usize>() / sizes.len().max(1),
        sizes.iter().max().unwrap_or(&0)
    );
    println!("Ô lệch so với tính lại toàn bộ: {mismatches}");
    Ok(mismatches == 0)
}
