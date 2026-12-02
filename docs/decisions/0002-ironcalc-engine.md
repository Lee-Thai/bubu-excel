# 0002: IronCalc làm engine công thức
Trạng thái: chốt sau spike Sprint 0 (2026-12-02). IronCalc 0.9.1 (Rust, MIT/Apache) bọc trong bubu-engine để thay được.
Dự phòng: calamine (đọc), rust_xlsxwriter (ghi), tự viết thêm hàm.

## Kết quả spike Sprint 0
Chạy `bubu-cli inspect` (so với giá trị Excel lưu sẵn trong file) và `bubu-cli compare` (so với LibreOffice 26.8 tính lại).
Chỉ ghi số liệu tổng hợp, không ghi nội dung file.

| | File mẫu 1 (kế toán cá nhân) | File mẫu 2 (công nợ phải trả) |
| --- | --- | --- |
| Đọc được | có | có |
| Số sheet | 11 | 13 |
| Ô có giá trị / ô công thức | 620 / 110 | 56.747 / 12.718 |
| Vùng dùng lớn nhất | 49 hàng x 13 cột | 875 hàng x 41 cột |
| Hàm dùng | SUM, HLOOKUP, IF, INDEX, MONTH, TODAY | VLOOKUP, IFNA, IF, COUNTIF, ROW, SUMIF, SUM |
| Hàm IronCalc thiếu | không | không |
| Lệch so với Excel lưu sẵn | 3 ô, đều có TODAY() (đúng, do khác ngày tính) | 0 |
| Lệch so với LibreOffice | 0 | 0 ô lệch thật; 4 ô LibreOffice tính khác Excel (xem dưới) |
| Mở file / tính lại (bản release, M1) | 4 ms / 2 ms | khoảng 105 ms / 6,6 giây |

- IronCalc 0.9.1 có khoảng 497 hàm (tài liệu cũ ghi 192).
- Giới hạn hàng cột: đúng 1.048.576 x 16.384. Đã test ghi và đọc ô XFD1048576, `SUM(D:D)` và `SUM(D7:D1048576)` (test trong crates/bubu-engine/src/tests.rs).
- Ô lỗi nhập tay (hằng #N/A) phải nhận ra bằng kiểu ô (CellType::ErrorValue), vì IronCalc trả lỗi dưới dạng chuỗi.

## Hệ quả
- **Hiệu năng:** file công nợ tính lại toàn bộ mất khoảng 6,6 giây. Nghi do 6.804 VLOOKUP và 1.193 COUNTIF quét vùng lớn. Mở file vẫn nhanh vì dùng giá trị lưu sẵn, nhưng mỗi lần sửa không được tính lại toàn bộ. Cần tính lại tăng dần (bubu-engine) và xử lý ở Sprint 6 như kế hoạch. Cập nhật Sprint 2: đã có tính lại tăng dần, tính lại toàn bộ còn khoảng 1,2 giây (xem 0006).
- **LibreOffice không phải đáp án tuyệt đối:** ở file 2, 4 ô (IF+COUNTIF, SUM, SUMIF) LibreOffice ra kết quả khác Excel, còn IronCalc khớp Excel. Vì vậy `bubu-cli compare` so ba bên: ô nào engine khớp giá trị Excel lưu sẵn thì tách riêng, không tính là lỗi.
- TODAY()/NOW() luôn lệch với giá trị Excel lưu sẵn. Đó không phải lỗi.

## Chưa kiểm ở spike này (thuộc sprint sau)
Ghi xlsx giữ định dạng (Sprint 3), định dạng có điều kiện và data validation (Sprint 7), file lớn hơn và tính lại tăng dần (Sprint 6).
