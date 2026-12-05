//! `bubu-cli inspect`: summary statistics, and engine results vs the values Excel saved.

use std::collections::BTreeMap;
use std::time::Instant;

use bubu_engine::Engine;
use bubu_model::CellValue;

use crate::{cached, diff, formulas, report, rules, Options};

pub fn run(opts: &Options) -> Result<bool, String> {
    let t0 = Instant::now();
    let mut engine = Engine::open_xlsx(&opts.file).map_err(|e| e.to_string())?;
    let load_ms = t0.elapsed().as_millis();
    let saved = engine.saved_formula_values().map_err(|e| e.to_string())?;
    let t1 = Instant::now();
    engine.recalculate();
    let calc_ms = t1.elapsed().as_millis();

    let names = engine.sheet_names();
    let snap = diff::snapshot(&engine)?;
    let mut uses: BTreeMap<String, usize> = BTreeMap::new();
    for addr in &snap.formula_cells {
        if let Some(f) = engine.formula(*addr).map_err(|e| e.to_string())? {
            for name in formulas::function_names(&f) {
                *uses.entry(name).or_default() += 1;
            }
        }
    }
    let max_row = engine.cells().iter().map(|a| a.row).max().unwrap_or(0);
    let max_col = engine.cells().iter().map(|a| a.col).max().unwrap_or(0);

    println!("Engine: IronCalc");
    println!("Mở file: {load_ms} ms, tính lại: {calc_ms} ms");
    println!("Số sheet: {}", engine.sheet_count());
    println!(
        "Số ô có giá trị: {}, ô công thức: {}",
        snap.values.len(),
        snap.formula_cells.len()
    );
    println!("Hàng lớn nhất: {max_row}, cột lớn nhất: {max_col}");

    println!("Hàm dùng trong công thức ({} hàm):", uses.len());
    let mut missing = Vec::new();
    for (name, n) in &uses {
        let ok = Engine::supports_function(name);
        if !ok {
            missing.push(name.clone());
        }
        println!(
            "  {name}: {n} lần{}",
            if ok { "" } else { "  <- IronCalc CHƯA hỗ trợ" }
        );
    }
    println!(
        "Hàm chưa hỗ trợ: {}",
        if missing.is_empty() {
            "không có".into()
        } else {
            missing.join(", ")
        }
    );

    let mut errors: BTreeMap<&str, usize> = BTreeMap::new();
    for v in snap.values.values() {
        if let CellValue::Error(e) = v {
            *errors.entry(e.code()).or_default() += 1;
        }
    }
    println!("Ô lỗi sau khi tính: {}", errors.values().sum::<usize>());
    for (code, n) in &errors {
        println!("  {code}: {n}");
    }

    rules::print(&engine)?;

    let excel = cached::read(&opts.file)?;
    if excel.sheet_names.len() != engine.sheet_count() {
        println!(
            "Cảnh báo: số sheet khác nhau (file {}, engine {})",
            excel.sheet_names.len(),
            engine.sheet_count()
        );
    }
    let diffs = diff::compare(&snap.values, &excel.values);
    report::print_diffs(
        &diffs,
        &snap.formula_cells,
        &|a| diff::functions_in(&engine, a),
        &names,
        "engine",
        "Excel lưu sẵn",
        opts,
    );
    // What the app reports after opening: cells using the date, time or random
    // numbers (and cells depending on them) are left out.
    let app_check = engine.compare_with_saved(&saved).map_err(|e| e.to_string())?;
    println!(
        "Ô lệch app sẽ báo (bỏ ô dùng TODAY/NOW/RAND và ô phụ thuộc): {}",
        app_check.len()
    );
    Ok(app_check.is_empty())
}
