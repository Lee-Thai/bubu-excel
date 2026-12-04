//! Lists of areas as Excel writes them ("A1:B5 D2"), for the rules the engine
//! keeps itself (data validation): reading, writing, removing a selection, and
//! following inserted or deleted rows and columns.

use bubu_model::column_to_letters;

use crate::Axis;

/// (first row, first column, last row, last column), 1-based, inclusive.
pub(crate) type Area = (u32, u32, u32, u32);

/// "C12" → (12, 3). "$" signs are ignored.
fn cell(s: &str) -> Option<(u32, u32)> {
    let s = s.replace('$', "");
    let split = s.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = s.split_at(split);
    if letters.is_empty() {
        return None;
    }
    let mut col = 0u32;
    for c in letters.chars() {
        col = col * 26 + (c.to_ascii_uppercase() as u32).checked_sub('A' as u32)? + 1;
    }
    let row: u32 = digits.parse().ok()?;
    (row > 0 && col > 0).then_some((row, col))
}

/// "A1:B5 D2" → its areas; parts that cannot be read are skipped.
pub(crate) fn parse(sqref: &str) -> Vec<Area> {
    sqref
        .split_whitespace()
        .filter_map(|part| {
            let (a, b) = part.split_once(':').unwrap_or((part, part));
            let ((r1, c1), (r2, c2)) = (cell(a)?, cell(b)?);
            Some((r1.min(r2), c1.min(c2), r1.max(r2), c1.max(c2)))
        })
        .collect()
}

pub(crate) fn format(areas: &[Area]) -> String {
    areas
        .iter()
        .map(|&(r1, c1, r2, c2)| {
            let first = format!("{}{r1}", column_to_letters(c1));
            if (r1, c1) == (r2, c2) {
                first
            } else {
                format!("{first}:{}{r2}", column_to_letters(c2))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn contains(areas: &[Area], row: u32, col: u32) -> bool {
    areas
        .iter()
        .any(|&(r1, c1, r2, c2)| (r1..=r2).contains(&row) && (c1..=c2).contains(&col))
}

/// `a` without the cells of `cut`: up to four areas (above, below, left, right).
fn subtract_one(a: Area, cut: Area) -> Vec<Area> {
    let (r1, c1, r2, c2) = a;
    let (x1, y1, x2, y2) = cut;
    if x1 > r2 || x2 < r1 || y1 > c2 || y2 < c1 {
        return vec![a];
    }
    let mut out = Vec::new();
    if r1 < x1 {
        out.push((r1, c1, x1 - 1, c2));
    }
    if x2 < r2 {
        out.push((x2 + 1, c1, r2, c2));
    }
    let (mid1, mid2) = (r1.max(x1), r2.min(x2));
    if c1 < y1 {
        out.push((mid1, c1, mid2, y1 - 1));
    }
    if y2 < c2 {
        out.push((mid1, y2 + 1, mid2, c2));
    }
    out
}

/// `areas` without the cells of every area of `cuts`.
pub(crate) fn subtract(areas: &[Area], cuts: &[Area]) -> Vec<Area> {
    let mut out = areas.to_vec();
    for &cut in cuts {
        out = out.into_iter().flat_map(|a| subtract_one(a, cut)).collect();
    }
    out
}

/// The areas after inserting (`delta` > 0) or deleting (`delta` < 0) rows or
/// columns at `at`: areas below or right of `at` move, an area across it grows
/// or shrinks, and deleted cells drop out.
pub(crate) fn shift(areas: &[Area], axis: Axis, at: u32, delta: i64) -> Vec<Area> {
    // Position after the change of index i, or None if it was deleted.
    let moved = |i: u32| -> Option<u32> {
        let (i, at) = (i as i64, at as i64);
        if i < at {
            Some(i as u32)
        } else if delta < 0 && i < at - delta {
            None
        } else {
            Some((i + delta).clamp(1, u32::MAX as i64) as u32)
        }
    };
    let span = |first: u32, last: u32| -> Option<(u32, u32)> {
        if delta > 0 {
            // Inserting inside an area makes it grow; at its first line, it moves.
            return Some((moved(first)?, moved(last)?));
        }
        let deleted_end = at as i64 - delta - 1;
        let a = if (first as i64) < at as i64 || first as i64 > deleted_end {
            moved(first)?
        } else if (last as i64) > deleted_end {
            at
        } else {
            return None;
        };
        let b = if (last as i64) > deleted_end {
            moved(last)?
        } else if (last as i64) >= at as i64 {
            at.checked_sub(1)?
        } else {
            last
        };
        (a <= b).then_some((a, b))
    };
    let limit = match axis {
        Axis::Rows => 1_048_576,
        Axis::Columns => 16_384,
    };
    areas
        .iter()
        .filter_map(|&(r1, c1, r2, c2)| {
            let (a, b) = match axis {
                Axis::Rows => span(r1, r2)?,
                Axis::Columns => span(c1, c2)?,
            };
            let (a, b) = (a.min(limit), b.min(limit));
            Some(match axis {
                Axis::Rows => (a, c1, b, c2),
                Axis::Columns => (r1, a, r2, b),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_areas() {
        let a = parse("A1:B5 $D$2 c3:a1 junk");
        assert_eq!(a, vec![(1, 1, 5, 2), (2, 4, 2, 4), (1, 1, 3, 3)]);
        assert_eq!(format(&a[..2]), "A1:B5 D2");
        assert!(contains(&a, 2, 4) && !contains(&a, 6, 1));
    }

    #[test]
    fn removes_a_selection() {
        // A 5x5 block with its middle cell removed: four pieces, 24 cells.
        let left = subtract(&[(1, 1, 5, 5)], &[(3, 3, 3, 3)]);
        let cells: u32 = left.iter().map(|&(a, b, c, d)| (c - a + 1) * (d - b + 1)).sum();
        assert_eq!(cells, 24);
        assert!(!contains(&left, 3, 3) && contains(&left, 3, 2) && contains(&left, 5, 5));
        assert!(subtract(&[(2, 2, 4, 4)], &[(1, 1, 9, 9)]).is_empty());
        assert_eq!(subtract(&[(2, 2, 4, 4)], &[(7, 7, 9, 9)]), vec![(2, 2, 4, 4)]);
    }

    #[test]
    fn follows_inserted_and_deleted_rows() {
        let a = [(2, 1, 10, 1)];
        assert_eq!(shift(&a, Axis::Rows, 5, 3), vec![(2, 1, 13, 1)]);
        assert_eq!(shift(&a, Axis::Rows, 2, 3), vec![(5, 1, 13, 1)]);
        assert_eq!(shift(&a, Axis::Rows, 11, 3), vec![(2, 1, 10, 1)]);
        assert_eq!(shift(&a, Axis::Rows, 5, -2), vec![(2, 1, 8, 1)]);
        assert_eq!(shift(&a, Axis::Rows, 1, -3), vec![(1, 1, 7, 1)]);
        assert_eq!(shift(&a, Axis::Rows, 8, -5), vec![(2, 1, 7, 1)]);
        assert!(shift(&a, Axis::Rows, 1, -20).is_empty());
        assert_eq!(shift(&[(3, 2, 3, 4)], Axis::Columns, 1, 1), vec![(3, 3, 3, 5)]);
        assert_eq!(shift(&[(3, 2, 3, 4)], Axis::Columns, 3, -1), vec![(3, 2, 3, 3)]);
    }
}
