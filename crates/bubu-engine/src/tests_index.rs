//! Vendor patch 0006 (column indexes, lookups reading only the used area) must
//! not change any result: lookups and criteria over long columns of mixed
//! values give the same values with the patch on and off (IronCalc's own
//! walk), in a full and in a partial recalculation.

use bubu_model::{CellAddr, CellValue};

use crate::Engine;

const ROWS: u32 = 300;

/// Values of the looked-up column: text in mixed case, numbers, text that
/// reads as a number, decimals close to each other, booleans, errors, "".
const KEYS: [&str; 22] = [
    "KH5", "kh5", "Kh7", "5", "'5", "7.5", "0.3", "=0.1+0.2", "1", "=1-2^-53", "-3", "1E-20", "TRUE",
    "=\"\"", "=1/0", "Đức", "đức", "ĐỨC", "=A3", "12", "'12", "x y",
];

/// What the formulas look for (criteria and lookup values).
const PROBES: [&str; 22] = [
    "\"kh5\"",
    "\"KH5\"",
    "5",
    "\"5\"",
    "\"=5\"",
    "0.3",
    "1",
    "\"đức\"",
    "TRUE",
    "\"\"",
    "\"<>5\"",
    "\"kh*\"",
    "Sheet1!A7",
    "\"#DIV/0!\"",
    "-3",
    "\"1/1/2024\"",
    "\"x\"",
    "12",
    "\"12\"",
    "7.5",
    "\"x y\"",
    "1E-20",
];

fn rng(seed: u64) -> impl FnMut(u64) -> u64 {
    let mut s = seed;
    move |n| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s % n
    }
}

fn book() -> Engine {
    let mut rand = rng(0x1d3e_7a11);
    let mut e = Engine::new_empty().unwrap();
    e.model_mut().add_sheet("Sheet2").unwrap();
    for r in 1..=ROWS {
        // A few gaps in the key column.
        if rand(15) != 0 {
            let key = KEYS[rand(KEYS.len() as u64) as usize];
            e.set_input(CellAddr::new(0, r, 1), key).unwrap();
        }
        e.set_input(CellAddr::new(0, r, 2), &rand(40).to_string())
            .unwrap();
        e.set_input(CellAddr::new(0, r, 3), &format!("=B{r}*2")).unwrap();
    }
    let lookups = [
        "=IFNA(VLOOKUP({p},Sheet1!$A:$C,2,0),\"-\")",
        "=VLOOKUP({p},Sheet1!$A$1:$C$300,3,FALSE)",
        "=COUNTIF(Sheet1!$A:$A,{p})",
        "=COUNTIF(Sheet1!$A$2:$A$290,{p})",
        "=COUNTIFS(Sheet1!$A:$A,{p},Sheet1!$B:$B,\">10\")",
        "=SUMIF(Sheet1!$A:$A,{p},Sheet1!$B:$B)",
        "=SUMIF(Sheet1!$A:$A,{p})",
        "=SUMIFS(Sheet1!$C:$C,Sheet1!$A:$A,{p},Sheet1!$B:$B,\"<30\")",
        "=AVERAGEIF(Sheet1!$A:$A,{p},Sheet1!$B:$B)",
        "=MATCH({p},Sheet1!$A:$A,0)",
        "=IFERROR(INDEX(Sheet1!$B$1:$B$300,MATCH({p},Sheet1!$A$1:$A$300,0)),\"-\")",
        "=HLOOKUP({p},Sheet1!$A$1:$C$2,1,FALSE)",
    ];
    let mut row = 1;
    for template in lookups {
        for probe in PROBES {
            let f = template.replace("{p}", probe);
            e.set_input(CellAddr::new(1, row, 1), &f).unwrap();
            row += 1;
        }
    }
    e
}

fn values(e: &Engine) -> Vec<(CellAddr, CellValue)> {
    e.cells().into_iter().map(|a| (a, e.value(a).unwrap())).collect()
}

fn compare(with: &[(CellAddr, CellValue)], without: &[(CellAddr, CellValue)]) {
    assert_eq!(with.len(), without.len());
    let wrong: Vec<String> = with
        .iter()
        .zip(without)
        .filter(|(a, b)| a != b)
        .map(|((addr, a), (_, b))| format!("{}: {a:?} (walking: {b:?})", addr.a1()))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} cells differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn indexes_give_the_same_results_as_walking() {
    let mut e = book();
    e.model_mut().set_column_index_enabled(false);
    e.recalculate();
    let without = values(&e);
    e.model_mut().set_column_index_enabled(true);
    e.recalculate();
    compare(&values(&e), &without);
}

#[test]
fn partial_recalc_with_indexes_matches() {
    let mut e = book();
    e.recalculate();
    let mut rand = rng(0xfeed);
    for _ in 0..8 {
        let r = 1 + rand(ROWS as u64) as u32;
        let key = KEYS[rand(KEYS.len() as u64) as usize];
        e.set_input(CellAddr::new(0, r, 1), key).unwrap();
        e.recalculate_changed();
        let partial = values(&e);
        e.model_mut().set_column_index_enabled(false);
        e.recalculate();
        compare(&partial, &values(&e));
        e.model_mut().set_column_index_enabled(true);
    }
}
