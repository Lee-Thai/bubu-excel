# 0020: Mảng động, LET, LAMBDA (Sprint 10a)

## Bối cảnh
Sprint 10 ban đầu gồm mảng động, LET, LAMBDA, Table và tên định nghĩa. Khảo sát IronCalc 0.9.1 (bản vendor) cho thấy:
- IronCalc đã tính FILTER, SORT, SORTBY, UNIQUE, SEQUENCE, TRANSPOSE, LET và LAMBDA gọi trực tiếp, có tràn ô và lỗi #SPILL!. Khi lưu, IronCalc ghi `cm="1"`, `<f t="array" ref=...>` và `xl/metadata.xml`, nên Excel đọc ra công thức tràn, không thêm `@`.
- Table thì khác. Khi mở file, IronCalc đổi tham chiếu cấu trúc thành vùng tuyệt đối (`=SUM(Bang1[Số tiền])` thành `=SUM($B$2:$B$4)`). Khi lưu, IronCalc bỏ mất `xl/tables/`. IronCalc cũng chưa có API cho tên định nghĩa. Muốn giữ được những thứ này phải sửa lõi IronCalc.

## Quyết định
- **Tách sprint.** Chủ dự án chốt ngày 05/12/2026: 10a làm mảng động, LET, LAMBDA. 10b (docs/plan/sprint-10b.md) làm Table, tham chiếu cấu trúc, tên định nghĩa. Cho tới khi xong 10b, lưu đè file có Table vẫn hiện cảnh báo "phần không giữ được" (decisions/0019).
- **Kiểm tra hàm.** Nhóm `dynamic` trong bubu-functions có 15 công thức gói kết quả mảng thành một giá trị (INDEX, ROWS, SUM...) và 12 công thức tràn ô. Mỗi ô của vùng tràn được so với kết quả Excel, kể cả ô ngay ngoài vùng tràn phải trống. Engine khớp Excel ở mọi ô. Engine cũng khớp LibreOffice ở mọi ô (`cargo test -p bubu-cli --test functions_vs_libreoffice`), trừ LAMBDA, vì LibreOffice không có LAMBDA (đánh dấu `lo_differs`).
- **Gõ vào ô trong vùng tràn: cho phép, như Excel 365.** Ô đó nhận giá trị mới, công thức gốc thành #SPILL!. Xoá giá trị chặn thì công thức tràn lại. Ô tràn không có nội dung riêng: sửa ô (F2) bắt đầu từ ô trống, thanh công thức hiện công thức gốc màu xám (`Engine::spill_formula`).
- **Mảng cũ (Ctrl+Shift+Enter) nhiều ô: không cho sửa hay xoá một phần**, như Excel. App báo "Không sửa được ô này". Mảng một ô vẫn sửa bình thường.
- **Tính lại.** Khi có mảng động, engine tính lại toàn bộ (`Recalc::Full`), vì vùng tràn đổi kích thước theo dữ liệu, đồ thị phụ thuộc không biết trước. File mẫu thật không có mảng động nên không chậm đi.
- **Lưu.** Test `dynamic_roundtrip` (dữ liệu giả) kiểm XML có `cm="1"`, `metadata.xml`, `_xlfn._xlws.SORT`, `_xlfn.LET(_xlpm.x,...)` và mở lại vẫn tính đúng. Đã mở file do engine ghi bằng Excel 16.54 trên Mac: mọi công thức hiện đúng, không có `@`, kể cả `SUM(C1#)`.

## Hệ quả
- LAMBDA chỉ chạy trên Excel 365. Excel 16.54 trên máy chủ dự án không có LAMBDA: tự gõ vào Excel cũng ra #NAME?. bubu ghi LAMBDA đúng định dạng Excel 365, nên file mở trên Excel 365 vẫn tính được.
- Chưa chặn xoá (phím Delete, dán đè) một phần mảng cũ nhiều ô. Chỉ chặn khi gõ vào ô. File sổ sách thật hiếm khi có loại mảng này.
- LAMBDA đặt tên (qua tên định nghĩa) để sang 10b, vì cần tên định nghĩa.
