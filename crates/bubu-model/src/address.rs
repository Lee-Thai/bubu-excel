/// A cell address. `sheet` counts from 0; `row`, `col` count from 1 like Excel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellAddr {
    pub sheet: u32,
    pub row: u32,
    pub col: u32,
}

impl CellAddr {
    pub fn new(sheet: u32, row: u32, col: u32) -> Self {
        Self { sheet, row, col }
    }

    /// A1 notation without the sheet name, e.g. "B7".
    pub fn a1(&self) -> String {
        format!("{}{}", column_to_letters(self.col), self.row)
    }
}

/// 1 -> "A", 27 -> "AA", 16384 -> "XFD".
pub fn column_to_letters(mut col: u32) -> String {
    let mut out = Vec::new();
    while col > 0 {
        let rem = (col - 1) % 26;
        out.push(b'A' + rem as u8);
        col = (col - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns() {
        assert_eq!(column_to_letters(1), "A");
        assert_eq!(column_to_letters(26), "Z");
        assert_eq!(column_to_letters(27), "AA");
        assert_eq!(column_to_letters(16_384), "XFD");
    }

    #[test]
    fn a1() {
        assert_eq!(CellAddr::new(0, 7, 2).a1(), "B7");
    }
}
