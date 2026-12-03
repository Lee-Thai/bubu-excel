//! Incremental recalculation must give exactly the same results as a full one.

use bubu_model::{CellAddr, CellRange, CellValue};

use crate::{Engine, Recalc};

fn at(sheet: u32, a1: &str) -> CellAddr {
    let col = a1
        .bytes()
        .take_while(u8::is_ascii_alphabetic)
        .fold(0u32, |n, b| n * 26 + (b - b'A' + 1) as u32);
    let row: u32 = a1
        .trim_start_matches(|c: char| c.is_ascii_alphabetic())
        .parse()
        .unwrap();
    CellAddr::new(sheet, row, col)
}

fn set(e: &mut Engine, sheet: u32, a1: &str, input: &str) {
    e.set_input(at(sheet, a1), input).unwrap();
}

fn num(e: &Engine, sheet: u32, a1: &str) -> f64 {
    match e.value(at(sheet, a1)).unwrap() {
        CellValue::Number(n) => n,
        v => panic!("{a1}: {v:?}"),
    }
}

/// Recalculates partially, then compares every cell with a full recalculation.
fn recalc_and_check(e: &mut Engine) -> Recalc {
    let r = e.recalculate_changed();
    let cells = e.cells();
    let partial: Vec<CellValue> = cells.iter().map(|&a| e.value(a).unwrap()).collect();
    e.recalculate();
    for (addr, before) in cells.iter().zip(partial) {
        assert_eq!(before, e.value(*addr).unwrap(), "ô {}", addr.a1());
    }
    r
}

#[test]
fn chain_and_range_follow_edit() {
    let mut e = Engine::new_empty().unwrap();
    set(&mut e, 0, "A1", "1");
    set(&mut e, 0, "B1", "=A1*2");
    set(&mut e, 0, "C1", "=B1+1");
    set(&mut e, 0, "D1", "=SUM(A1:C1)");
    set(&mut e, 0, "E1", "=SUM(A:A)");
    set(&mut e, 0, "F1", "=100");
    e.recalculate();
    set(&mut e, 0, "A1", "5");
    let r = recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "D1"), 5.0 + 10.0 + 11.0);
    // F1 does not depend on A1; only B1, C1, D1, E1 are recalculated.
    assert_eq!(r, Recalc::Partial(4));
}

#[test]
fn edit_far_down_a_whole_column() {
    let mut e = Engine::new_empty().unwrap();
    set(&mut e, 0, "B1", "=COUNTIF(A:A,\"x\")");
    set(&mut e, 0, "C1", "=SUM(A1:A10)");
    e.recalculate();
    set(&mut e, 0, "A1048576", "x");
    assert_eq!(recalc_and_check(&mut e), Recalc::Partial(1));
    assert_eq!(num(&e, 0, "B1"), 1.0);
}

#[test]
fn cross_sheet_and_lookup() {
    let mut e = Engine::new_empty().unwrap();
    e.model_mut().add_sheet("Bảng giá").unwrap();
    set(&mut e, 1, "A1", "SP01");
    set(&mut e, 1, "B1", "100");
    set(&mut e, 1, "A2", "SP02");
    set(&mut e, 1, "B2", "200");
    set(&mut e, 0, "A1", "SP02");
    set(&mut e, 0, "B1", "=IFNA(VLOOKUP(A1,'Bảng giá'!$A:$B,2,FALSE),0)");
    set(&mut e, 0, "C1", "=B1*'Bảng giá'!B1");
    e.recalculate();
    set(&mut e, 1, "B2", "250");
    recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "B1"), 250.0);
    set(&mut e, 0, "A1", "SP99");
    recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "B1"), 0.0);
}

#[test]
fn volatile_and_sumif() {
    let mut e = Engine::new_empty().unwrap();
    set(&mut e, 0, "A1", "1");
    set(&mut e, 0, "A2", "2");
    set(&mut e, 0, "A3", "3");
    set(&mut e, 0, "B2", "10");
    set(&mut e, 0, "C1", "=OFFSET(A1,1,1)");
    set(&mut e, 0, "C2", "=INDIRECT(\"B\"&2)");
    set(&mut e, 0, "C3", "=SUMIF(A1:A3,\">1\",B1:B3)");
    e.recalculate();
    set(&mut e, 0, "B2", "20");
    recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "C1"), 20.0);
    assert_eq!(num(&e, 0, "C2"), 20.0);
    assert_eq!(num(&e, 0, "C3"), 20.0);
}

#[test]
fn formula_edits_and_clear_rebuild_graph() {
    let mut e = Engine::new_empty().unwrap();
    set(&mut e, 0, "A1", "2");
    set(&mut e, 0, "A2", "3");
    set(&mut e, 0, "B1", "=A1*10");
    set(&mut e, 0, "C1", "=B1+1");
    e.recalculate();
    assert_eq!(e.formula_count(), 2);
    set(&mut e, 0, "B1", "=A2*10");
    recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "C1"), 31.0);
    // After the formula change, editing A2 must reach B1 and C1.
    set(&mut e, 0, "A2", "4");
    recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "C1"), 41.0);
    e.clear_range(&CellRange::new(0, 1, 2, 1, 2)).unwrap();
    recalc_and_check(&mut e);
    assert_eq!(num(&e, 0, "C1"), 1.0);
    assert_eq!(e.formula_count(), 1);
}

#[test]
fn let_and_dynamic_array_fall_back_correctly() {
    let mut e = Engine::new_empty().unwrap();
    set(&mut e, 0, "A1", "4");
    set(&mut e, 0, "B1", "=LET(x,A1,x*x)");
    set(&mut e, 0, "C1", "=SEQUENCE(A1)");
    set(&mut e, 0, "D1", "=SUM(C1:C10)");
    e.recalculate();
    set(&mut e, 0, "A1", "3");
    assert_eq!(recalc_and_check(&mut e), Recalc::Full);
    assert_eq!(num(&e, 0, "B1"), 9.0);
    assert_eq!(num(&e, 0, "D1"), 6.0);
}

/// Pseudo-random formula grid, many random edits, compared with full recalculation.
#[test]
fn random_edits_match_full_recalc() {
    let mut seed: u64 = 0x5eed_b0b0;
    let mut rand = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let mut e = Engine::new_empty().unwrap();
    e.model_mut().add_sheet("Sổ 2").unwrap();
    let cols = ["A", "B", "C", "D", "E", "F"];
    let cell = |rand: &mut dyn FnMut(u64) -> u64| {
        let sheet = rand(2) as u32;
        let a1 = format!("{}{}", cols[rand(6) as usize], 1 + rand(30));
        (sheet, a1)
    };
    let formula = |rand: &mut dyn FnMut(u64) -> u64| -> String {
        let c = |r: &mut dyn FnMut(u64) -> u64| cols[r(6) as usize];
        match rand(6) {
            0 => format!("={}{}+{}", c(rand), 1 + rand(30), rand(9)),
            1 => format!("=SUM({}1:{}30)", c(rand), c(rand)),
            2 => format!("='Sổ 2'!{}{}*2", c(rand), 1 + rand(30)),
            3 => format!("=COUNTIF({}:{},\">5\")", c(rand), c(rand)),
            4 => format!("=SUMIF(A1:A30,\">3\",{}1)", c(rand)),
            _ => format!("=IFERROR(VLOOKUP({},A1:F30,{},FALSE),-1)", rand(10), 1 + rand(6)),
        }
    };
    for _ in 0..150 {
        let (s, a1) = cell(&mut rand);
        let input = if rand(3) == 0 {
            formula(&mut rand)
        } else {
            rand(10).to_string()
        };
        set(&mut e, s, &a1, &input);
    }
    e.recalculate();
    for _ in 0..60 {
        for _ in 0..(1 + rand(3)) {
            let (s, a1) = cell(&mut rand);
            match rand(5) {
                0 => set(&mut e, s, &a1, &formula(&mut rand)),
                1 => {
                    let a = at(s, &a1);
                    e.clear_range(&CellRange::new(s, a.row, a.col, a.row, a.col))
                        .unwrap();
                }
                _ => set(&mut e, s, &a1, &rand(10).to_string()),
            }
        }
        recalc_and_check(&mut e);
    }
}

#[test]
fn exact_lookups_ignore_case_and_keep_wildcards() {
    let mut e = Engine::new_empty().unwrap();
    let rows = ["Đỗ An", "đỗ an", "Lê*Bình", "LÊ VĂN BÌNH"];
    for (i, name) in rows.iter().enumerate() {
        let row = i as u32 + 1;
        e.set_input(CellAddr::new(0, row, 1), name).unwrap();
        e.set_input(CellAddr::new(0, row, 2), &(row * 10).to_string())
            .unwrap();
    }
    let cases = [
        // The first match wins, whatever the case.
        ("=VLOOKUP(\"ĐỖ AN\",A1:B4,2,FALSE)", 10.0),
        ("=VLOOKUP(\"lê văn bình\",A1:B4,2,FALSE)", 40.0),
        ("=VLOOKUP(\"lê*bình\",A1:B4,2,FALSE)", 30.0),
        ("=VLOOKUP(\"*văn*\",A1:B4,2,FALSE)", 40.0),
        ("=VLOOKUP(\"lê~*bình\",A1:B4,2,FALSE)", 30.0),
        ("=MATCH(\"LÊ*BÌNH\",A1:A4,0)", 3.0),
        ("=IFERROR(VLOOKUP(\"đỗ\",A1:B4,2,FALSE),-1)", -1.0),
    ];
    for (i, (formula, _)) in cases.iter().enumerate() {
        e.set_input(CellAddr::new(0, i as u32 + 1, 4), formula).unwrap();
    }
    e.recalculate();
    for (i, (formula, expected)) in cases.iter().enumerate() {
        let v = e.value(CellAddr::new(0, i as u32 + 1, 4)).unwrap();
        assert_eq!(v, CellValue::Number(*expected), "{formula}");
    }
    e.set_input(CellAddr::new(0, 20, 4), "=HLOOKUP(\"ĐỖ AN\",A1:B4,2,FALSE)")
        .unwrap();
    e.recalculate();
    assert_eq!(
        e.value(CellAddr::new(0, 20, 4)).unwrap(),
        CellValue::Text("đỗ an".into())
    );
}
