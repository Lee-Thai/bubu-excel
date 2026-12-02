/// Lỗi Excel trong một ô.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    Null,
    Div0,
    Value,
    Ref,
    Name,
    Num,
    Na,
    Spill,
    Calc,
    Circ,
    /// Lỗi chung (#ERROR!) của engine.
    Error,
    /// Hàm chưa được hỗ trợ (#N/IMPL!).
    NotImplemented,
}

impl ErrorKind {
    pub fn code(&self) -> &'static str {
        match self {
            ErrorKind::Null => "#NULL!",
            ErrorKind::Div0 => "#DIV/0!",
            ErrorKind::Value => "#VALUE!",
            ErrorKind::Ref => "#REF!",
            ErrorKind::Name => "#NAME?",
            ErrorKind::Num => "#NUM!",
            ErrorKind::Na => "#N/A",
            ErrorKind::Spill => "#SPILL!",
            ErrorKind::Calc => "#CALC!",
            ErrorKind::Circ => "#CIRC!",
            ErrorKind::Error => "#ERROR!",
            ErrorKind::NotImplemented => "#N/IMPL!",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let all = [
            ErrorKind::Null,
            ErrorKind::Div0,
            ErrorKind::Value,
            ErrorKind::Ref,
            ErrorKind::Name,
            ErrorKind::Num,
            ErrorKind::Na,
            ErrorKind::Spill,
            ErrorKind::Calc,
            ErrorKind::Circ,
            ErrorKind::Error,
            ErrorKind::NotImplemented,
        ];
        let code = code.trim();
        all.into_iter().find(|e| e.code().eq_ignore_ascii_case(code))
    }
}

/// Giá trị đã tính của một ô.
#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(ErrorKind),
}

impl CellValue {
    /// Tên loại giá trị, dùng khi báo lệch mà không lộ nội dung ô.
    pub fn kind(&self) -> &'static str {
        match self {
            CellValue::Empty => "trống",
            CellValue::Number(_) => "số",
            CellValue::Text(_) => "chữ",
            CellValue::Bool(_) => "logic",
            CellValue::Error(_) => "lỗi",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_round_trip() {
        for code in ["#DIV/0!", "#N/A", "#name?", "#REF!", "#SPILL!"] {
            let kind = ErrorKind::from_code(code).expect(code);
            assert!(kind.code().eq_ignore_ascii_case(code));
        }
        assert_eq!(ErrorKind::from_code("abc"), None);
    }

    #[test]
    fn kinds() {
        assert_eq!(CellValue::Number(1.0).kind(), "số");
        assert_eq!(CellValue::Error(ErrorKind::Na).kind(), "lỗi");
    }
}

/// Hai số coi như bằng nhau nếu chỉ lệch do sai số số thực của máy tính
/// (kiểu 0,1 + 0,2 = 0,30000000000000004): lệch tương đối dưới 1e-12 và
/// tuyệt đối dưới 0,001. Lệch 0,01 đồng trở lên luôn bị coi là khác.
pub fn numbers_close(a: f64, b: f64) -> bool {
    let diff = (a - b).abs();
    let scale = a.abs().max(b.abs()).max(1.0);
    diff <= 1e-12 * scale && diff < 1e-3
}

#[cfg(test)]
mod close_tests {
    use super::numbers_close;

    #[test]
    fn only_float_noise_is_ignored() {
        assert!(numbers_close(0.1 + 0.2, 0.3));
        assert!(numbers_close(1e12 + 1e-4, 1e12));
        assert!(!numbers_close(100.1, 100.0));
        assert!(!numbers_close(1_250_000_000.01, 1_250_000_000.0));
        assert!(!numbers_close(5e12 + 1.0, 5e12));
    }
}

impl CellValue {
    /// Bằng nhau, số lệch cực nhỏ do làm tròn vẫn tính là bằng.
    pub fn same_as(&self, other: &CellValue) -> bool {
        match (self, other) {
            (CellValue::Number(a), CellValue::Number(b)) => numbers_close(*a, *b),
            _ => self == other,
        }
    }
}
