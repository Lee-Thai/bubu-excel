# Lộ trình

Cỡ việc (S/M/L) là ước lượng tương đối, không phải số ngày.

| Giai đoạn | Sprint | Tên | Kết quả cuối sprint | Cỡ |
| --- | --- | --- | --- | --- |
| 0. Chuẩn bị | 0 | Nền móng và kiểm chứng | Repo, CI, app Tauri trống chạy được, thử IronCalc đọc file mẫu | M |
| 1. Bản dùng được | 1 | Khung app và lưới | Giao diện đúng thiết kế, lưới cuộn mượt, nhập được dữ liệu | L |
| 1. Bản dùng được | 2 | Công thức cơ bản và mở xlsx | Mở được file mẫu, hàm chính tính đúng | L |
| 1. Bản dùng được | 3 | Định dạng và lưu xlsx | Định dạng số và ô, lưu lại mở được trong Excel | L |
| 1. Bản dùng được | 4 | Thao tác bảng tính | Copy/paste, kéo điền, undo/redo, sort, filter, nhiều sheet | L |
| 1. Bản dùng được | 5 | Tiếng Việt, thông báo, đóng gói | Gõ Telex/VNI, hộp thoại lỗi, tự lưu, file cài .dmg và .exe | M |
| 2. Tương thích tốt | 6 | Mở rộng hàm và hiệu năng | Khoảng 300 hàm, file công nợ mở nhanh | L |
| 2. Tương thích tốt | 7 | Định dạng có điều kiện, kiểm tra dữ liệu | Duplicate values, data validation, tìm thay thế, cảnh báo khoá không khớp | M |
| 2. Tương thích tốt | 8 | In ấn và xuất file | In A4, xuất PDF và CSV, mở .xls/.xlsm | M |
| 2. Tương thích tốt | 9 | Hồi quy và đánh bóng | 2 file mẫu khớp LibreOffice mọi ô | M |
| 3. Hoàn thiện | 10 | Mảng động, hàm nâng cao | FILTER, SORT, UNIQUE, LET, LAMBDA, tràn ô | M |
| 3. Hoàn thiện | 10b | Table và tên định nghĩa | Giữ Table, tham chiếu cấu trúc, tên định nghĩa khi lưu | M |
| 3. Hoàn thiện | 11 | Tính năng phụ | Group, link ngoài, mật khẩu file, đa ngôn ngữ, tự cập nhật | M |

Cách làm: dán prompt dưới đây vào Claude Code, thay số sprint.

    Đọc CLAUDE.md và docs/plan/sprint-NN.md. Làm Sprint NN.
    Trước khi code, tóm tắt kế hoạch gồm các bước và file sẽ đụng tới.
    Sau đó làm lần lượt, chạy test sau mỗi bước.
    Khi xong, tự kiểm từng mục "Hoàn thành khi" và báo mục nào chưa đạt.
    Không làm việc của sprint khác.
