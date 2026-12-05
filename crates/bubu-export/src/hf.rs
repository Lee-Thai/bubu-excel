//! Excel header and footer codes: `&L`, `&C`, `&R` sections, `&P` page,
//! `&N` page count, `&D` date, `&T` time, `&A` sheet, `&F` file, `&&`.
//! Font codes (`&"Arial,Bold"`, `&12`, `&B`...) are skipped; only the size is kept.

/// What the codes stand for on one page.
pub struct Fields<'a> {
    pub page: u32,
    pub pages: u32,
    pub sheet: &'a str,
    pub file: &'a str,
    /// "dd/mm/yyyy" and "hh:mm".
    pub date: &'a str,
    pub time: &'a str,
}

/// Text of the left, centre and right sections, and a font size if one is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sections {
    pub left: String,
    pub center: String,
    pub right: String,
    pub size: Option<f64>,
}

impl Sections {
    pub fn is_empty(&self) -> bool {
        self.left.is_empty() && self.center.is_empty() && self.right.is_empty()
    }
}

fn text(s: &mut Sections, section: usize) -> &mut String {
    match section {
        0 => &mut s.left,
        2 => &mut s.right,
        _ => &mut s.center,
    }
}

pub fn expand(code: &str, f: &Fields) -> Sections {
    let mut out = Sections::default();
    // Text before any section code goes in the centre.
    let mut section = 1;
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            text(&mut out, section).push(c);
            continue;
        }
        match chars.next() {
            Some('L') => section = 0,
            Some('C') => section = 1,
            Some('R') => section = 2,
            Some('P') => {
                // "&P+1" offsets the number.
                let mut n = i64::from(f.page);
                if let Some(&sign @ ('+' | '-')) = chars.peek() {
                    chars.next();
                    let mut digits = String::new();
                    while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                        digits.push(*d);
                        chars.next();
                    }
                    let k: i64 = digits.parse().unwrap_or(0);
                    n += if sign == '+' { k } else { -k };
                }
                text(&mut out, section).push_str(&n.to_string());
            }
            Some('N') => text(&mut out, section).push_str(&f.pages.to_string()),
            Some('D') => text(&mut out, section).push_str(f.date),
            Some('T') => text(&mut out, section).push_str(f.time),
            Some('A') => text(&mut out, section).push_str(f.sheet),
            Some('F') => text(&mut out, section).push_str(f.file),
            Some('Z') => {}
            Some('&') => text(&mut out, section).push('&'),
            Some('"') => {
                for c in chars.by_ref() {
                    if c == '"' {
                        break;
                    }
                }
            }
            Some('K') => {
                // Colour: 6 hex digits or a theme reference of the same length.
                for _ in 0..6 {
                    chars.next();
                }
            }
            Some(d) if d.is_ascii_digit() => {
                let mut digits = d.to_string();
                while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                    digits.push(*d);
                    chars.next();
                }
                out.size = digits.parse().ok().filter(|s: &f64| *s > 0.0);
            }
            // &B &I &U &E &S &X &Y &G and anything unknown: formatting only.
            _ => {}
        }
    }
    out
}

/// Today's date and the time as Excel prints them (Vietnam time, UTC+7).
pub fn now() -> (String, String) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        + 7 * 3600;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil(days);
    (
        format!("{d:02}/{m:02}/{y}"),
        format!("{:02}:{:02}", rem / 3600, rem % 3600 / 60),
    )
}

/// Days since 1970-01-01 -> (year, month, day) (Howard Hinnant's algorithm).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> Fields<'static> {
        Fields {
            page: 2,
            pages: 5,
            sheet: "Sổ cái",
            file: "so.xlsx",
            date: "05/12/2026",
            time: "09:30",
        }
    }

    #[test]
    fn expands_sections_and_codes() {
        let s = expand("&L&\"Arial,Bold\"&14&A&CTrang &P / &N&R&D &T &&", &fields());
        assert_eq!(s.left, "Sổ cái");
        assert_eq!(s.center, "Trang 2 / 5");
        assert_eq!(s.right, "05/12/2026 09:30 &");
        assert_eq!(s.size, Some(14.0));
        assert_eq!(expand("Trang &P+1", &fields()).center, "Trang 3");
        assert_eq!(expand("&KFF0000&BĐỏ", &fields()).center, "Đỏ");
    }

    #[test]
    fn converts_days_to_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_427), (2025, 12, 5));
    }
}
