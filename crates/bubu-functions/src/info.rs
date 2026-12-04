//! Information functions.
use crate::{c, Case};

pub const CASES: &[Case] = &[
    c("=ISBLANK(E1)", "TRUE"),
    c("=ISBLANK(A1)", "FALSE"),
    c("=ISERR(1/0)", "TRUE"),
    c("=ISERR(NA())", "FALSE"),
    c("=ISERROR(NA())", "TRUE"),
    c("=ISEVEN(A1)", "FALSE"),
    c("=ISODD(A1)", "TRUE"),
    c("=ISLOGICAL(TRUE)", "TRUE"),
    c("=ISNA(NA())", "TRUE"),
    c("=ISNONTEXT(A1)", "TRUE"),
    c("=ISNUMBER(C1)", "FALSE"),
    c("=ISTEXT(C1)", "TRUE"),
    c("=ISFORMULA(A1)", "FALSE"),
    c("=ISREF(A1)", "TRUE"),
    c("=NA()", "#N/A"),
    c("=N(TRUE)", "1"),
    c("=N(\"chữ\")", "0"),
    c("=TYPE(C1)", "2"),
    c("=TYPE(A1)", "1"),
    c("=ERROR.TYPE(1/0)", "2"),
    c("=ERROR.TYPE(NA())", "7"),
    c("=SHEET()", "1"),
    c("=SHEETS()", "1"),
];
