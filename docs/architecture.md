# Kiến trúc

## Crate (phụ thuộc một chiều, từ dưới lên)
| Crate | Việc | Phụ thuộc |
| --- | --- | --- |
| bubu-model | Cấu trúc workbook, sheet, cell, style, lỗi Excel | không |
| bubu-format | Định dạng số, ngày, tiền (kế toán, ₫, [Red], dd/mm/yyyy, custom) | model |
| bubu-vi | So khớp và sắp xếp tiếng Việt, tìm/thay thế bỏ dấu hoặc bỏ hoa thường | không |
| bubu-engine | Bọc IronCalc (UserModel: undo/redo, decisions/0009), tính lại tăng dần, đồ thị phụ thuộc, copy/paste, chèn/xoá hàng cột, sheet, sắp xếp, AutoFilter, định dạng có điều kiện, kiểm tra dữ liệu, tìm/thay thế, công thức tra cứu không khớp khoá (decisions/0017), thiết lập trang và vùng in theo sheet (decisions/0018) | model, vi |
| bubu-functions | Bảng test hàm: công thức trên dữ liệu giả và kết quả Excel, mỗi nhóm hàm một file (decisions/0016) | model, engine |
| bubu-xlsx | Đọc ghi xlsx, tiền tố _xlfn., ô gộp, sheet ẩn, autofilter, freeze panes, kiểm tra dữ liệu, thiết lập trang, vùng in và tiêu đề lặp; khi lưu chép lại phần IronCalc bỏ mất (decisions/0008); mở .xls bằng calamine (decisions/0018) | model, engine |
| bubu-export | Chia trang để in, vẽ PDF (krilla, font hệ thống nhúng vào), xuất CSV UTF-8 (decisions/0018) | model, engine |
| bubu-cli | Công cụ so từng ô với LibreOffice | tất cả |
| app/src-tauri | Lệnh Tauri (set_cell, get_range, open, save...), menu, tự lưu | tất cả crate |

## Ranh giới
- Rust giữ mô hình dữ liệu và tính toán. Frontend chỉ hiển thị và gửi lệnh qua Tauri.
- Grid vẽ bằng canvas, cuộn ảo hoá; nhập liệu qua ô input ẩn đặt đúng vị trí ô đang sửa để gõ Telex/VNI đúng.
- Lưu thưa (sparse). Tham chiếu cả cột (A:A, D7:D1048576) chỉ quét vùng có dữ liệu.
- Giới hạn mục tiêu: 1.048.576 hàng x 16.384 cột.

## Frontend (app/src)
features/grid, features/formula-bar, features/sheet-tabs, features/format, features/menu, features/toolbar, features/clipboard, features/structure, features/data (sắp xếp, lọc), features/context-menu, features/cond-format, features/validation (hộp thoại, nút ▾, lời nhắc), features/find, features/rules (dòng không khớp khoá, trạng thái hộp thoại), features/print (thiết lập trang, in, xuất PDF/CSV, ngắt trang), shared/ui, shared/i18n, styles/tokens.css.

## Kiểm thử
Unit test từng crate; test vòng đọc ghi (mở, lưu, mở lại); so từng ô với LibreOffice trên fixtures/; CI trên macOS aarch64 và Windows.
