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
