# 0016: bubu-functions là bảng test hàm, không viết lại hàm
Trạng thái: chốt (Sprint 6).

## Vì sao
Kế hoạch ban đầu coi bubu-functions là nơi viết các hàm IronCalc chưa có. Khi làm Sprint 6 thì IronCalc đã có khoảng 500 hàm, gồm mọi hàm trong danh sách của sprint (SUMPRODUCT, ROUNDUP, TEXT, EOMONTH, DATEDIF, IFS, SWITCH, XLOOKUP, MATCH…). Viết lại sẽ có hai bản cùng một hàm. Cái còn thiếu là bằng chứng các hàm đó cho đúng kết quả Excel.

## Làm gì
- bubu-functions chứa bảng test: mỗi nhóm hàm một file (`logical.rs`, `math.rs`, `text.rs`, `date.rs`, `info.rs`, `lookup.rs`, `statistical.rs`, `financial.rs`, `engineering.rs`, `database.rs`). Mỗi dòng là một công thức trên dữ liệu giả và kết quả Excel cho.
- Test của crate (chạy cả trên CI) tính bảng bằng engine và so với kết quả Excel; đồng thời đếm số hàm khác nhau được test (phải từ 300).
- `crates/bubu-cli/tests/functions_vs_libreoffice.rs` ghi bảng ra xlsx, cho LibreOffice tính lại, so từng dòng. Không có LibreOffice (CI) thì bỏ qua. Dòng nào LibreOffice tính khác Excel thì ghi `lo_differs` kèm lý do.
- Hàm nào IronCalc tính sai thì sửa trong vendor bằng patch (0007: STDEVA/VARA, CONVERT độ C, VALUETOTEXT).
- Phụ thuộc đổi thành `bubu-functions -> bubu-engine, bubu-model`. Không crate nào phụ thuộc bubu-functions, nên không ngược chiều.

## Kết quả
396 hàm được test, khớp Excel trên engine và khớp LibreOffice (trừ các dòng `lo_differs`).

## Còn thiếu
IronCalc chưa có SLOPE, INTERCEPT, STEYX, AGGREGATE. Chưa file sổ sách nào dùng; khi cần thì viết vào vendor bằng patch mới.
