//! Writes a large fake workbook shaped like a receivables ledger, to measure recalculation
//! (docs/perf.md). Only made-up data: codes KH00001.., amounts from a fixed pseudo-random
//! sequence, so every run gives the same file.
//!
//!     cargo run --release -p bubu-cli --example perf_book -- <out.xlsx> [scale]
//!
//! Scale 1: 2,000 customers, 5,000 ledger rows, 10,000 VLOOKUP over whole columns
//! (one in ten codes is missing, so IFNA catches #N/A), 9,000 COUNTIF, 2,000 SUMIF.

use rust_xlsxwriter::{Formula, Workbook, XlsxError};

struct Lcg(u64);

impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

fn main() -> Result<(), XlsxError> {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("usage: perf_book <out.xlsx> [scale]");
    let scale: u32 = args
        .next()
        .map_or(1, |s| s.parse().expect("scale must be a number"));
    let customers = 2_000 * scale;
    let ledger = 5_000 * scale;
    let mut rng = Lcg(42);
    let mut wb = Workbook::new();

    let list = wb.add_worksheet().set_name("DanhMuc")?;
    for (c, h) in ["Mã", "Tên", "Đơn giá"].iter().enumerate() {
        list.write_string(0, c as u16, *h)?;
    }
    for i in 1..=customers {
        list.write_string(i, 0, format!("KH{i:05}"))?;
        list.write_string(i, 1, format!("Khách hàng số {i}"))?;
        list.write_number(i, 2, (1_000 + rng.next(99_000)) as f64)?;
    }

    let book = wb.add_worksheet().set_name("ChiTiet")?;
    for (c, h) in ["Ngày", "Mã", "SL", "Tên", "Thành tiền", "Lần", "Ghi chú"]
        .iter()
        .enumerate()
    {
        book.write_string(0, c as u16, *h)?;
    }
    for r in 1..=ledger {
        let n = r + 1;
        // One code in ten is not in the list.
        let code = if rng.next(10) == 0 {
            format!("KX{:05}", rng.next(customers as u64) + 1)
        } else {
            format!("KH{:05}", rng.next(customers as u64) + 1)
        };
        book.write_number(r, 0, (46_000 + rng.next(365)) as f64)?;
        book.write_string(r, 1, code)?;
        book.write_number(r, 2, (1 + rng.next(50)) as f64)?;
        book.write_formula(
            r,
            3,
            Formula::new(format!("=IFNA(VLOOKUP(B{n},DanhMuc!$A:$C,2,FALSE),\"\")")),
        )?;
        book.write_formula(
            r,
            4,
            Formula::new(format!("=IFNA(VLOOKUP(B{n},DanhMuc!$A:$C,3,0),0)*C{n}")),
        )?;
        book.write_formula(r, 5, Formula::new(format!("=COUNTIF($B:$B,B{n})")))?;
        book.write_formula(r, 6, Formula::new(format!("=IF(F{n}>1,\"Trùng\",\"\")")))?;
    }

    let sum = wb.add_worksheet().set_name("TongHop")?;
    for (c, h) in ["Mã", "Phát sinh", "Số dòng", "Có trong sổ"].iter().enumerate() {
        sum.write_string(0, c as u16, *h)?;
    }
    for r in 1..=customers {
        let n = r + 1;
        sum.write_formula(r, 0, Formula::new(format!("=DanhMuc!A{n}")))?;
        sum.write_formula(
            r,
            1,
            Formula::new(format!("=SUMIF(ChiTiet!$B:$B,A{n},ChiTiet!$E:$E)")),
        )?;
        sum.write_formula(r, 2, Formula::new(format!("=COUNTIF(ChiTiet!$B:$B,A{n})")))?;
        sum.write_formula(
            r,
            3,
            Formula::new(format!("=IF(COUNTIF(ChiTiet!$B:$B,A{n})>0,\"Có\",\"Không\")")),
        )?;
    }

    wb.save(&out)?;
    println!("{out}: {customers} customers, {ledger} ledger rows");
    Ok(())
}
