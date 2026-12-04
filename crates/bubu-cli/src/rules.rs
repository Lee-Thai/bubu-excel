//! Part of `bubu-cli inspect`: conditional formatting and lookups that miss
//! their key, per sheet. Counts only, sheets by number (Sheet#1...).

use bubu_engine::Engine;

pub fn print(engine: &Engine) -> Result<(), String> {
    let mut rules = 0;
    let mut lines = Vec::new();
    for sheet in 0..engine.sheet_count() as u32 {
        let list = engine.conditional_formats(sheet).map_err(|e| e.to_string())?;
        if list.is_empty() {
            continue;
        }
        rules += list.len();
        let mut kinds: Vec<String> = list.iter().map(|f| serde_kind(&f.rule)).collect();
        kinds.sort();
        kinds.dedup();
        let shown = engine
            .cells()
            .into_iter()
            .filter(|a| a.sheet == sheet)
            .filter(|&a| {
                let base = engine.cell_style(a).ok();
                let look = engine.cell_look(a).ok();
                match (base, look) {
                    (Some(b), Some((s, bar))) => bar.is_some() || s != b,
                    _ => false,
                }
            })
            .count();
        lines.push(format!(
            "  Sheet#{}: {} quy tắc ({}), {} ô đang được tô",
            sheet + 1,
            list.len(),
            kinds.join(", "),
            shown
        ));
    }
    println!("Định dạng có điều kiện: {rules} quy tắc");
    for l in lines {
        println!("{l}");
    }

    let mut total = 0;
    let mut lines = Vec::new();
    for sheet in 0..engine.sheet_count() as u32 {
        let rows = engine.lookup_miss_rows(sheet);
        if rows.is_empty() {
            continue;
        }
        total += rows.len();
        lines.push(format!(
            "  Sheet#{}: {} dòng ({} ô tra cứu)",
            sheet + 1,
            rows.len(),
            engine.lookup_miss_cells(sheet).len()
        ));
    }
    println!("Dòng không khớp khoá (VLOOKUP/HLOOKUP/MATCH/XLOOKUP tìm chính xác không thấy): {total}");
    for l in lines {
        println!("{l}");
    }
    Ok(())
}

fn serde_kind(rule: &bubu_model::CondRule) -> String {
    use bubu_model::CondRule::*;
    match rule {
        Duplicate => "trùng".into(),
        Unique => "duy nhất".into(),
        Compare { .. } => "so sánh".into(),
        Formula { .. } => "công thức".into(),
        DataBar { .. } => "thanh dữ liệu".into(),
        Other { name } => name.clone(),
    }
}
