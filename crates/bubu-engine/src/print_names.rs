//! The print area and print titles as Excel writes them in the defined names
//! `_xlnm.Print_Area` and `_xlnm.Print_Titles`: "'Sổ cái'!$A$1:$J$200" or
//! "Sheet1!$A:$B,Sheet1!$1:$2". IronCalc keeps only the first part of a list
//! like the second one, so the engine reads and writes them itself.

use bubu_model::{column_to_letters, CellRange, PrintTitles};

pub const PRINT_AREA: &str = "_xlnm.Print_Area";
pub const PRINT_TITLES: &str = "_xlnm.Print_Titles";

const MAX_ROW: u32 = 1_048_576;
const MAX_COL: u32 = 16_384;

/// Splits on commas outside quoted sheet names.
fn parts(formula: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    for (i, c) in formula.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            ',' if !quoted => {
                out.push(formula[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(formula[start..].trim());
    out.into_iter().filter(|p| !p.is_empty()).collect()
}

/// The reference after the sheet name ("$A$1:$J$20" of "'X'!$A$1:$J$20").
fn reference(part: &str) -> &str {
    match part.rfind('!') {
        Some(i) => &part[i + 1..],
        None => part,
    }
}

fn letters(s: &str) -> Option<u32> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut col = 0u32;
    for c in s.chars() {
        col = col.checked_mul(26)? + (c.to_ascii_uppercase() as u32 - 'A' as u32 + 1);
    }
    (1..=MAX_COL).contains(&col).then_some(col)
}

fn number(s: &str) -> Option<u32> {
    let n: u32 = s.parse().ok()?;
    (1..=MAX_ROW).contains(&n).then_some(n)
}

/// One end of a reference: (row, col), either of which may be absent ("A" or "5").
fn end(s: &str) -> Option<(Option<u32>, Option<u32>)> {
    let s = s.replace('$', "");
    let split = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
    let (l, d) = s.split_at(split);
    let col = if l.is_empty() { None } else { Some(letters(l)?) };
    let row = if d.is_empty() { None } else { Some(number(d)?) };
    (col.is_some() || row.is_some()).then_some((row, col))
}

/// (first row, first col, last row, last col) of "A1:J20", "A:B", "1:2" or "C5".
fn area(reference: &str) -> Option<(u32, u32, u32, u32)> {
    let (a, b) = reference.split_once(':').unwrap_or((reference, reference));
    let ((r1, c1), (r2, c2)) = (end(a)?, end(b)?);
    let rows = match (r1, r2) {
        (Some(x), Some(y)) => (x.min(y), x.max(y)),
        (None, None) => (1, MAX_ROW),
        _ => return None,
    };
    let cols = match (c1, c2) {
        (Some(x), Some(y)) => (x.min(y), x.max(y)),
        (None, None) => (1, MAX_COL),
        _ => return None,
    };
    Some((rows.0, cols.0, rows.1, cols.1))
}

/// The areas of a `_xlnm.Print_Area` formula; parts that cannot be read are skipped.
pub fn parse_print_area(formula: &str, sheet: u32) -> Vec<CellRange> {
    parts(formula.trim_start_matches('='))
        .into_iter()
        .filter_map(|p| area(reference(p)))
        .map(|(r1, c1, r2, c2)| CellRange::new(sheet, r1, c1, r2, c2))
        .collect()
}

/// The rows and columns of a `_xlnm.Print_Titles` formula.
pub fn parse_print_titles(formula: &str) -> PrintTitles {
    let mut titles = PrintTitles::default();
    for p in parts(formula.trim_start_matches('=')) {
        match area(reference(p)) {
            Some((r1, 1, r2, MAX_COL)) => titles.rows = Some((r1, r2)),
            Some((1, c1, MAX_ROW, c2)) => titles.cols = Some((c1, c2)),
            _ => {}
        }
    }
    titles
}

/// A print area or title typed in the page setup dialog that cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadReference;

/// Print areas typed in the page setup dialog: "A1:G50" or "A1:G50, I1:K20"
/// (a sheet name and "$" are allowed). Err when a part cannot be read.
pub fn parse_area_text(text: &str, sheet: u32) -> Result<Vec<CellRange>, BadReference> {
    parts(text.trim().trim_start_matches('=').replace(';', ",").as_str())
        .into_iter()
        .map(|p| area(reference(p)).ok_or(BadReference))
        .map(|a| a.map(|(r1, c1, r2, c2)| CellRange::new(sheet, r1, c1, r2, c2)))
        .collect()
}

/// Rows repeated at the top, typed as "1:2", "$1:$2" or "3". Ok(None) when empty.
pub fn parse_rows_text(text: &str) -> Result<Option<(u32, u32)>, BadReference> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let (a, b) = reference(t)
        .split_once(':')
        .unwrap_or((reference(t), reference(t)));
    let row = |s: &str| number(s.trim().trim_start_matches('$')).ok_or(BadReference);
    let (x, y) = (row(a)?, row(b)?);
    Ok(Some((x.min(y), x.max(y))))
}

/// Columns repeated at the left, typed as "A:B", "$A:$B" or "C". Ok(None) when empty.
pub fn parse_cols_text(text: &str) -> Result<Option<(u32, u32)>, BadReference> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let (a, b) = reference(t)
        .split_once(':')
        .unwrap_or((reference(t), reference(t)));
    let col = |s: &str| letters(s.trim().trim_start_matches('$')).ok_or(BadReference);
    let (x, y) = (col(a)?, col(b)?);
    Ok(Some((x.min(y), x.max(y))))
}

/// "A1:G50, I1:K20" for the dialog.
pub fn area_text(areas: &[CellRange]) -> String {
    areas
        .iter()
        .map(|r| {
            let first = format!("{}{}", column_to_letters(r.first_col), r.first_row);
            if (r.first_row, r.first_col) == (r.last_row, r.last_col) {
                first
            } else {
                format!("{first}:{}{}", column_to_letters(r.last_col), r.last_row)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// "'Sổ cái'" or "Sheet1": the sheet name as a formula writes it.
pub fn quote_sheet(name: &str) -> String {
    let plain = !name.is_empty()
        && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.is_ascii();
    if plain {
        name.to_string()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// `_xlnm.Print_Area` for the areas; None when there are none.
pub fn format_print_area(sheet_name: &str, areas: &[CellRange]) -> Option<String> {
    let sheet = quote_sheet(sheet_name);
    let parts: Vec<String> = areas
        .iter()
        .map(|r| {
            let first = format!("${}${}", column_to_letters(r.first_col), r.first_row);
            if (r.first_row, r.first_col) == (r.last_row, r.last_col) {
                format!("{sheet}!{first}")
            } else {
                format!(
                    "{sheet}!{first}:${}${}",
                    column_to_letters(r.last_col),
                    r.last_row
                )
            }
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(","))
}

/// `_xlnm.Print_Titles` (columns first, as Excel writes it); None when there are none.
pub fn format_print_titles(sheet_name: &str, titles: &PrintTitles) -> Option<String> {
    let sheet = quote_sheet(sheet_name);
    let mut parts = Vec::new();
    if let Some((c1, c2)) = titles.cols {
        parts.push(format!(
            "{sheet}!${}:${}",
            column_to_letters(c1),
            column_to_letters(c2)
        ));
    }
    if let Some((r1, r2)) = titles.rows {
        parts.push(format!("{sheet}!${r1}:${r2}"));
    }
    (!parts.is_empty()).then(|| parts.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_print_areas() {
        let areas = parse_print_area("'Sổ cái'!$A$1:$J$200,'Sổ cái'!$L$3", 2);
        assert_eq!(
            areas,
            vec![CellRange::new(2, 1, 1, 200, 10), CellRange::new(2, 3, 12, 3, 12)]
        );
        assert_eq!(
            format_print_area("Sổ cái", &areas).as_deref(),
            Some("'Sổ cái'!$A$1:$J$200,'Sổ cái'!$L$3")
        );
        assert_eq!(
            parse_print_area("'a,b'!$B$2:$C$3", 0),
            vec![CellRange::new(0, 2, 2, 3, 3)]
        );
        assert!(parse_print_area("#REF!", 0).is_empty());
        assert_eq!(format_print_area("Sheet1", &[]), None);
    }

    #[test]
    fn reads_and_writes_print_titles() {
        let t = parse_print_titles("Sheet1!$A:$B,Sheet1!$5:$6");
        assert_eq!(
            t,
            PrintTitles {
                rows: Some((5, 6)),
                cols: Some((1, 2))
            }
        );
        assert_eq!(
            format_print_titles("Sheet1", &t).as_deref(),
            Some("Sheet1!$A:$B,Sheet1!$5:$6")
        );
        let rows_only = parse_print_titles("'It''s'!$1:$1");
        assert_eq!(
            rows_only,
            PrintTitles {
                rows: Some((1, 1)),
                cols: None
            }
        );
        assert_eq!(
            format_print_titles("It's", &rows_only).as_deref(),
            Some("'It''s'!$1:$1")
        );
        assert_eq!(format_print_titles("S", &PrintTitles::default()), None);
    }

    #[test]
    fn reads_what_the_dialog_types() {
        assert_eq!(
            parse_area_text("a1:g50; $I$1:$K$20", 1),
            Ok(vec![
                CellRange::new(1, 1, 1, 50, 7),
                CellRange::new(1, 1, 9, 20, 11)
            ])
        );
        assert_eq!(parse_area_text("", 0), Ok(vec![]));
        assert!(parse_area_text("A1:G", 0).is_err());
        assert_eq!(
            area_text(&[CellRange::new(0, 1, 1, 50, 7), CellRange::new(0, 3, 3, 3, 3)]),
            "A1:G50, C3"
        );
        assert_eq!(parse_rows_text(" $2:$1 "), Ok(Some((1, 2))));
        assert_eq!(parse_rows_text("3"), Ok(Some((3, 3))));
        assert_eq!(parse_rows_text(""), Ok(None));
        assert!(parse_rows_text("A:B").is_err());
        assert_eq!(parse_cols_text("b:a"), Ok(Some((1, 2))));
        assert!(parse_cols_text("1:2").is_err());
    }
}
