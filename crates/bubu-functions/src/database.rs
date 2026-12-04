//! Database functions, on the table H1:J7 (Loại, Vùng, Tiền) with the criteria L1:L2 (Loại = táo).
use crate::{c, lo_differs, Case};

pub const CASES: &[Case] = &[
    c("=DSUM(H1:J7,\"Tiền\",L1:L2)", "30"),
    c("=DAVERAGE(H1:J7,3,L1:L2)", "10"),
    c("=DCOUNT(H1:J7,\"Tiền\",L1:L2)", "3"),
    c("=DCOUNTA(H1:J7,\"Vùng\",L1:L2)", "3"),
    c("=DMAX(H1:J7,\"Tiền\",L1:L2)", "15"),
    c("=DMIN(H1:J7,\"Tiền\",L1:L2)", "5"),
    c("=DPRODUCT(H1:J7,\"Tiền\",L1:L2)", "750"),
    c("=DSTDEV(H1:J7,\"Tiền\",L1:L2)", "5"),
    c("=DSTDEVP(H1:J7,\"Tiền\",L1:L2)", "4.08248290464"),
    c("=DVAR(H1:J7,\"Tiền\",L1:L2)", "25"),
    c("=DVARP(H1:J7,\"Tiền\",L1:L2)", "16.6666666667"),
    // LibreOffice: #VALUE! (several rows match)
    lo_differs("=DGET(H1:J7,\"Vùng\",L1:L2)", "#NUM!"),
];
