//! Logical functions.
use crate::{c, lo_differs, Case};

pub const CASES: &[Case] = &[
    c("=AND(TRUE,1>0,A1=3)", "TRUE"),
    c("=AND(A1:A10>0)", "TRUE"),
    c("=AND(TRUE,FALSE)", "FALSE"),
    c("=OR(FALSE,A2>5)", "TRUE"),
    // LibreOffice: #VALUE! (no array evaluation outside an array formula)
    lo_differs("=OR(A1:A3>8)", "FALSE"),
    c("=NOT(A1>5)", "TRUE"),
    c("=XOR(TRUE,FALSE,TRUE)", "FALSE"),
    c("=XOR(A1>1,A2>1)", "FALSE"),
    c("=IF(A1>2,\"lớn\",\"nhỏ\")", "\"lớn\""),
    c("=IF(A3>2,\"lớn\")", "FALSE"),
    c("=IFS(A1>5,\"a\",A1>2,\"b\",TRUE,\"c\")", "\"b\""),
    c("=IFS(A1>5,\"a\")", "#N/A"),
    c("=IFERROR(1/0,\"lỗi\")", "\"lỗi\""),
    c("=IFERROR(A1*2,0)", "6"),
    c("=IFNA(VLOOKUP(\"xoài\",C1:C10,1,0),\"không có\")", "\"không có\""),
    c("=IFNA(1/0,0)", "#DIV/0!"),
    c("=SWITCH(A1,1,\"một\",3,\"ba\",\"khác\")", "\"ba\""),
    c("=SWITCH(C2,\"táo\",1,\"cam\",2)", "2"),
    c("=SWITCH(9,1,\"x\")", "#N/A"),
    c("=TRUE()", "TRUE"),
    c("=FALSE()", "FALSE"),
];
