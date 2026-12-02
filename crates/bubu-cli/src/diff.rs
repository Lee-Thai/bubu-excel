//! So hai bộ giá trị ô và phân loại chỗ lệch.

use std::collections::{BTreeSet, HashSet};

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellValue};

use crate::cached::Values;

/// Giá trị engine đã tính cùng danh sách ô là công thức.
pub struct Snapshot {
    pub values: Values,
    pub formula_cells: HashSet<CellAddr>,
}

pub fn snapshot(engine: &Engine) -> Result<Snapshot, String> {
    let mut values = Values::new();
    let mut formula_cells = HashSet::new();
    for addr in engine.cells() {
        let v = engine.value(addr).map_err(|e| e.to_string())?;
        if engine.formula(addr).map_err(|e| e.to_string())?.is_some() {
            formula_cells.insert(addr);
        }
        if !matches!(&v, CellValue::Empty) && v != CellValue::Text(String::new()) {
            values.insert(addr, v);
        }
    }
    Ok(Snapshot {
        values,
        formula_cells,
    })
}

/// Tên các hàm (không phải nội dung công thức) trong ô, dùng khi báo lệch.
pub fn functions_in(engine: &Engine, addr: CellAddr) -> Vec<String> {
    let mut names = match engine.formula(addr) {
        Ok(Some(f)) => crate::formulas::function_names(&f),
        _ => Vec::new(),
    };
    names.dedup();
    names
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiffKind {
    /// Một bên có giá trị, bên kia trống.
    Missing,
    /// Khác loại (số so với chữ...).
    Type,
    Number,
    Text,
    Bool,
    Error,
}

impl DiffKind {
    pub fn label(&self) -> &'static str {
        match self {
            DiffKind::Missing => "một bên trống",
            DiffKind::Type => "khác loại",
            DiffKind::Number => "khác số",
            DiffKind::Text => "khác chữ",
            DiffKind::Bool => "khác logic",
            DiffKind::Error => "khác mã lỗi",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diff {
    pub addr: CellAddr,
    pub kind: DiffKind,
    pub left: CellValue,
    pub right: CellValue,
}

fn numbers_close(a: f64, b: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= 1e-9 * scale
}

fn classify(left: &CellValue, right: &CellValue) -> Option<DiffKind> {
    use CellValue::*;
    match (left, right) {
        (Empty, Empty) => None,
        (Empty, _) | (_, Empty) => Some(DiffKind::Missing),
        (Number(a), Number(b)) => (!numbers_close(*a, *b)).then_some(DiffKind::Number),
        (Text(a), Text(b)) => (a != b).then_some(DiffKind::Text),
        (Bool(a), Bool(b)) => (a != b).then_some(DiffKind::Bool),
        (Error(a), Error(b)) => (a != b).then_some(DiffKind::Error),
        _ => Some(DiffKind::Type),
    }
}

/// Hai giá trị coi như bằng nhau (số sai lệch rất nhỏ vẫn tính là bằng).
pub fn same(left: &CellValue, right: &CellValue) -> bool {
    classify(left, right).is_none()
}

/// So từng ô có giá trị ở ít nhất một bên.
pub fn compare(left: &Values, right: &Values) -> Vec<Diff> {
    let addrs: BTreeSet<&CellAddr> = left.keys().chain(right.keys()).collect();
    let empty = CellValue::Empty;
    addrs
        .into_iter()
        .filter_map(|addr| {
            let l = left.get(addr).unwrap_or(&empty);
            let r = right.get(addr).unwrap_or(&empty);
            classify(l, r).map(|kind| Diff {
                addr: *addr,
                kind,
                left: l.clone(),
                right: r.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bubu_model::ErrorKind;

    fn vals(items: &[(u32, CellValue)]) -> Values {
        items
            .iter()
            .map(|(r, v)| (CellAddr::new(0, *r, 1), v.clone()))
            .collect()
    }

    #[test]
    fn finds_each_kind() {
        let l = vals(&[
            (1, CellValue::Number(1.0)),
            (2, CellValue::Number(0.1 + 0.2)),
            (3, CellValue::Text("a".into())),
            (4, CellValue::Error(ErrorKind::Na)),
            (5, CellValue::Number(5.0)),
        ]);
        let r = vals(&[
            (1, CellValue::Number(2.0)),
            (2, CellValue::Number(0.3)),
            (3, CellValue::Number(3.0)),
            (4, CellValue::Error(ErrorKind::Ref)),
            (6, CellValue::Bool(true)),
        ]);
        let kinds: Vec<(u32, DiffKind)> = compare(&l, &r).iter().map(|d| (d.addr.row, d.kind)).collect();
        assert_eq!(
            kinds,
            vec![
                (1, DiffKind::Number),
                (3, DiffKind::Type),
                (4, DiffKind::Error),
                (5, DiffKind::Missing),
                (6, DiffKind::Missing),
            ]
        );
    }
}
