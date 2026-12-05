//! Data validation: what may be typed into cells (a list, numbers, dates, a
//! text length, or a formula), and what to say when it is not. Serialised in
//! camelCase for the UI; bubu-xlsx reads and writes `<dataValidation>`.

use serde::{Deserialize, Serialize};

use crate::CompareOp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ValidationKind {
    /// Anything (only the input message is used).
    #[default]
    Any,
    /// One of a list: `value1` is "a,b,c" or a reference "=$A$1:$A$9".
    List,
    /// Whole numbers compared with `value1` (and `value2`).
    Whole,
    Decimal,
    /// Dates; the values are written dd/mm/yyyy or as a formula "=$B$1".
    Date,
    /// Times of day, hh:mm.
    Time,
    /// The number of characters typed.
    TextLength,
    /// `value1` is a formula that must be TRUE, relative to the top-left cell.
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorStyle {
    /// The value is refused.
    #[default]
    Stop,
    /// The user is asked whether to keep the value.
    Warning,
    /// The user is told, and may keep the value.
    Information,
}

/// One validation rule of a sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Validation {
    /// "A2:A100 C2"
    pub range: String,
    pub kind: ValidationKind,
    /// Ignored for Any, List and Custom.
    pub op: CompareOp,
    /// As the user writes it (see `ValidationKind`); a formula starts with "=".
    pub value1: String,
    /// Second bound for Between / NotBetween.
    #[serde(default)]
    pub value2: String,
    /// An empty cell is always accepted when true.
    pub allow_blank: bool,
    /// For List: show the ▾ button next to the cell.
    pub dropdown: bool,
    pub show_input: bool,
    #[serde(default)]
    pub prompt_title: String,
    #[serde(default)]
    pub prompt: String,
    pub show_error: bool,
    pub error_style: ErrorStyle,
    #[serde(default)]
    pub error_title: String,
    #[serde(default)]
    pub error: String,
}

impl Default for Validation {
    fn default() -> Self {
        Self {
            range: String::new(),
            kind: ValidationKind::Any,
            op: CompareOp::Between,
            value1: String::new(),
            value2: String::new(),
            allow_blank: true,
            dropdown: true,
            show_input: true,
            prompt_title: String::new(),
            prompt: String::new(),
            show_error: true,
            error_style: ErrorStyle::Stop,
            error_title: String::new(),
            error: String::new(),
        }
    }
}

/// Why a value may not go into a cell, and what to tell the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Invalid {
    pub style: ErrorStyle,
    /// The rule's title and message; empty when the rule has none (the UI then says it).
    pub title: String,
    pub message: String,
}

/// The items of a literal list, "a, b,c" → ["a", "b", "c"].
pub fn list_items(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Days from 1899-12-30 (Excel's serial date) to a calendar date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468 + 25_569
}

fn civil_from_days(serial: i64) -> (i64, i64, i64) {
    let z = serial - 25_569 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// "31/12/2024" → 45657. None if it is not a valid date.
pub fn parse_date_dmy(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.trim().split(['/', '-', '.']).collect();
    let [d, m, y] = parts[..] else { return None };
    let (d, m, y): (i64, i64, i64) = (
        d.trim().parse().ok()?,
        m.trim().parse().ok()?,
        y.trim().parse().ok()?,
    );
    let y = if y < 100 { y + 2000 } else { y };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let serial = days_from_civil(y, m, d);
    // 31/02 rolls over to March: refuse it.
    (civil_from_days(serial) == (y, m, d)).then_some(serial as f64)
}

/// 45657 → "31/12/2024".
pub fn format_date_dmy(serial: f64) -> String {
    let (y, m, d) = civil_from_days(serial.floor() as i64);
    format!("{d:02}/{m:02}/{y}")
}

/// "13:30" → 0.5625. None if it is not a time of day.
pub fn parse_time(s: &str) -> Option<f64> {
    let mut it = s.trim().split(':');
    let h: f64 = it.next()?.trim().parse().ok()?;
    let m: f64 = it.next().map_or(Some(0.0), |m| m.trim().parse().ok())?;
    let sec: f64 = it.next().map_or(Some(0.0), |x| x.trim().parse().ok())?;
    if it.next().is_some()
        || !(0.0..24.0).contains(&h)
        || !(0.0..60.0).contains(&m)
        || !(0.0..60.0).contains(&sec)
    {
        return None;
    }
    Some((h * 3600.0 + m * 60.0 + sec) / 86_400.0)
}

/// 0.5625 → "13:30".
pub fn format_time(fraction: f64) -> String {
    let secs = (fraction.fract() * 86_400.0).round() as i64;
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if s == 0 {
        format!("{h:02}:{m:02}")
    } else {
        format!("{h:02}:{m:02}:{s:02}")
    }
}

/// A value as written in the file (`<formula1>`) to the way the user writes it.
pub fn value_from_xlsx(kind: ValidationKind, formula: &str) -> String {
    let f = formula.trim();
    if f.is_empty() {
        return String::new();
    }
    match kind {
        ValidationKind::List => match f.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            Some(items) => items.replace("\"\"", "\""),
            None => format!("={f}"),
        },
        ValidationKind::Custom => format!("={f}"),
        _ => match f.parse::<f64>() {
            Ok(n) if kind == ValidationKind::Date => format_date_dmy(n),
            Ok(n) if kind == ValidationKind::Time => format_time(n),
            Ok(_) => f.to_string(),
            Err(_) => format!("={f}"),
        },
    }
}

/// The way the user writes a value to `<formula1>` text. None if it cannot be
/// read (a date that is not dd/mm/yyyy, a bound that is not a number...).
pub fn value_to_xlsx(kind: ValidationKind, value: &str) -> Option<String> {
    let v = value.trim();
    if let Some(formula) = v.strip_prefix('=') {
        let formula = formula.trim();
        return (!formula.is_empty()).then(|| formula.to_string());
    }
    if v.is_empty() {
        return None;
    }
    match kind {
        ValidationKind::List => {
            let items = list_items(v);
            (!items.is_empty()).then(|| format!("\"{}\"", items.join(",").replace('"', "\"\"")))
        }
        ValidationKind::Custom => Some(v.to_string()),
        ValidationKind::Date => parse_date_dmy(v).map(|n| n.to_string()),
        ValidationKind::Time => parse_time(v).map(|n| n.to_string()),
        _ => v.parse::<f64>().ok().map(|n| n.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        assert_eq!(parse_date_dmy("01/01/2024"), Some(45292.0));
        assert_eq!(parse_date_dmy("31/12/2024"), Some(45657.0));
        assert_eq!(parse_date_dmy("29/02/2024"), Some(45351.0));
        assert_eq!(parse_date_dmy("30/02/2024"), None);
        assert_eq!(parse_date_dmy("1-3-24"), Some(45352.0));
        assert_eq!(format_date_dmy(45657.0), "31/12/2024");
        assert_eq!(format_date_dmy(1.0), "31/12/1899");
        assert_eq!(parse_time("13:30"), Some(0.5625));
        assert_eq!(format_time(0.5625), "13:30");
        assert_eq!(parse_time("24:00"), None);
    }

    #[test]
    fn values_convert_to_and_from_the_file() {
        use ValidationKind::*;
        assert_eq!(
            value_to_xlsx(List, "Có, Không ,\"x\""),
            Some("\"Có,Không,\"\"x\"\"\"".into())
        );
        assert_eq!(value_from_xlsx(List, "\"Có,Không,\"\"x\"\"\""), "Có,Không,\"x\"");
        assert_eq!(value_to_xlsx(List, "=$A$1:$A$5"), Some("$A$1:$A$5".into()));
        assert_eq!(value_from_xlsx(List, "$A$1:$A$5"), "=$A$1:$A$5");
        assert_eq!(value_to_xlsx(Date, "01/01/2024"), Some("45292".into()));
        assert_eq!(value_from_xlsx(Date, "45292"), "01/01/2024");
        assert_eq!(value_to_xlsx(Date, "2024-13-01"), None);
        assert_eq!(value_to_xlsx(Whole, "100"), Some("100".into()));
        assert_eq!(value_to_xlsx(Whole, "abc"), None);
        assert_eq!(value_from_xlsx(Decimal, "$B$1"), "=$B$1");
        assert_eq!(
            value_to_xlsx(Custom, "=COUNTIF($A:$A,A2)=1"),
            Some("COUNTIF($A:$A,A2)=1".into())
        );
        assert_eq!(value_from_xlsx(Custom, "A2>0"), "=A2>0");
    }
}
