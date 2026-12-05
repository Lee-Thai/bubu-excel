# Sprint 10b: Table và tên định nghĩa (Giai đoạn 3)

Mục tiêu: giữ đúng Table và tên định nghĩa trong file thật của người dùng.

Tách ra từ sprint 10 (xem sprint-10.md). Chủ dự án có dùng Table và tên định nghĩa trong file thật, nên làm ngay sau 10a.

## Việc cần làm
- Giữ Table khi lưu: chép lại `xl/tables/` và quan hệ của nó, giống cách bubu-xlsx đang giữ thiết lập trang.
- Giữ công thức tham chiếu có cấu trúc (`Bảng1[Cột]`): IronCalc hiện đổi thành vùng cố định khi mở. Cần patch IronCalc mới, ghi vào decisions.
- Tên định nghĩa do người dùng đặt: đọc, tính, ghi lại vào `definedNames`.
- LAMBDA đặt tên (qua tên định nghĩa).
- Bỏ "bảng (Table)" khỏi cảnh báo khi lưu một khi đã giữ được.

## Hoàn thành khi
file có Table, công thức tham chiếu cấu trúc và tên định nghĩa (dữ liệu giả) mở, sửa, lưu rồi mở lại bằng Excel không mất gì và không báo lỗi; kết quả khớp Excel.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
