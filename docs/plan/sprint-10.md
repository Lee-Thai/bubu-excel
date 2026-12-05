# Sprint 10: Mảng động và LET, LAMBDA (Giai đoạn 3, phần 10a)

Mục tiêu: hàm mảng động của Excel 365.

Sprint 10 ban đầu gồm cả Table và tên định nghĩa. Chủ dự án chốt ngày 05/12/2026 tách làm hai phần cho an toàn: phần này (10a) làm mảng động, LET và LAMBDA; Table và tên định nghĩa chuyển sang sprint-10b.md. Lý do: IronCalc đã tính đúng mảng động, còn giữ Table khi lưu cần sửa lõi IronCalc (xem decisions/0020).

## Việc cần làm
- FILTER, SORT, SORTBY, UNIQUE, SEQUENCE, TRANSPOSE và tràn ô; LET; LAMBDA gọi trực tiếp.
- Bảng test hàm mảng động trong bubu-functions, so cả vùng tràn với Excel và với LibreOffice.
- Gõ vào ô trong vùng tràn thì công thức gốc hiện #SPILL!, như Excel 365. Không cho sửa một phần mảng cũ (Ctrl+Shift+Enter) nhiều ô.
- Lưu rồi mở lại giữ công thức mảng động; Excel mở không có `@`.

## Hoàn thành khi
công thức mảng động của Excel 365 trong file thử tính đúng và tràn ô đúng.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
