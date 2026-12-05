# Hiệu năng tính toán

Đo trên Mac M1, bản release, ngày 04/12/2026 (Sprint 6). Chỉ ghi số liệu tổng hợp, không ghi nội dung file.

## Cách đo
- File mẫu thật: `bubu-cli recalc <file> --limit 0` cho thời gian tính lại toàn bộ và 20 lần sửa thử một ô. Lệnh này cũng so kết quả tính lại một phần với tính lại toàn bộ.
- Mở file: `time bubu-cli inspect <file> --limit 0`. Thời gian gồm đọc xlsx, tính lại toàn bộ và so với giá trị Excel lưu sẵn.
- File giả cỡ lớn: `cargo run --release -p bubu-cli --example perf_book -- <out.xlsx> <scale>`. File giả mô phỏng sổ công nợ: danh mục khách hàng, sổ chi tiết có VLOOKUP cả cột (1/10 mã không có trong danh mục, nên IFNA bắt #N/A), COUNTIF cả cột để đánh dấu trùng, và bảng tổng hợp dùng SUMIF/COUNTIF. Dữ liệu là mã KH00001… và số giả, sinh cố định nên lần nào cũng ra cùng một file.

## Kết quả

| File | Công thức | Tính lại toàn bộ | Sửa một ô (trung vị / lâu nhất) | Mở file |
| --- | --- | --- | --- | --- |
| Mẫu 1 (kế toán cá nhân) | 110 | 0 ms | 0,1 / 0,1 ms | dưới 0,01 giây |
| Mẫu 2 (công nợ phải trả) | 12.718 | 471 → **211 ms** | 0,4 / 80 → **18 ms** | **0,4 giây** |
| Giả, scale 1 (5.000 dòng sổ) | 28.000 | 12.807 → **20 ms** | 0,7 / 7.377 → **9,5 ms** | |
| Giả, scale 4 (20.000 dòng sổ, xlsx 1,3 MB) | 112.000 | **95 ms** | 2,6 / **41 ms** | **1,3 giây** |

Số trước mũi tên là trước Sprint 6, số sau là sau khi có chỉ mục cột (decisions/0015). Ở mọi file, kết quả tính lại một phần khớp với tính lại toàn bộ (0 ô lệch).

Đóng góp của từng bước, đo trên file giả scale 1:
- Chỉ mục cột cho VLOOKUP/COUNTIF/SUMIF, VLOOKUP chỉ đọc phần cột có dữ liệu: 12,8 giây → 2,0 giây.
- Đo vùng có dữ liệu của sheet một lần cho mỗi lượt tính (`Worksheet::dimension()` duyệt toàn bộ sheet): 2,0 giây → 19 ms.
- Gom vùng trùng nhau trong đồ thị phụ thuộc (`deps.rs`): lần sửa ô chậm nhất ở scale 4 từ 2,8 giây → 42 ms.

## Giao diện khi tính
- Mở file: giá trị Excel lưu sẵn hiện ngay; tính lại toàn bộ chạy ở luồng nền rồi mới thay vào (từ Sprint 2, `workbook_file.rs`).
- Sửa ô: tính lại một phần chạy ngay trong lệnh. Lâu nhất 41 ms trên file 112.000 công thức, ngắn hơn ba khung hình, nên chưa cần đưa ra luồng nền.

## Bộ nhớ và xuất PDF (Sprint 9)

Đo ngày 05/12/2026, bản release, `/usr/bin/time -l` với `bubu-cli inspect` (mở file) và `bubu-cli pdf` (xuất PDF mọi sheet hiện, không ghi ra đĩa). Bộ nhớ là RSS đỉnh của cả tiến trình.

| File | Mở file | Bộ nhớ khi mở | Xuất PDF | Bộ nhớ khi xuất |
| --- | --- | --- | --- | --- |
| Mẫu 1 | dưới 0,01 giây | khoảng 11 MB | 13 trang, 0,03 giây | khoảng 16 MB |
| Mẫu 2 | 0,38 giây | khoảng 30 MB | 521 trang, 3,3 → **0,65 giây** | khoảng 35 MB |
| Giả, scale 4 | 1,27 giây | khoảng 90 MB | 751 trang, 11,0 → **1,8 giây** | khoảng 95 MB |

Xuất PDF chậm vì mỗi ô chữ đều qua bộ shape (rustybuzz), và bộ shape dựng lại bảng tra của font mỗi lần gọi. Giờ chữ Latin, tiếng Việt dựng sẵn dấu và ký hiệu thường được xếp glyph trực tiếp theo độ rộng (khớp với cách đo độ rộng khi chia trang). Chữ có dấu tổ hợp rời hoặc chữ cần nối (Ả Rập, Thái...) vẫn đi qua bộ shape. Cái mất đi là kerning giữa vài cặp chữ, không đáng kể với sổ sách.

## Mục tiêu Sprint 6
"File công nợ mở và tính lại dưới 3 giây": đạt. File mẫu 0,4 giây; file giả lớn gấp gần 9 lần số công thức mất 1,3 giây.
