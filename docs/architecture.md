# Kiến trúc

## Crate (phụ thuộc một chiều, từ dưới lên)
| Crate | Việc | Phụ thuộc |
| --- | --- | --- |
| bubu-model | Cấu trúc workbook, sheet, cell, style, lỗi Excel | không |
| bubu-format | Định dạng số, ngày, tiền (kế toán, ₫, [Red], dd/mm/yyyy, custom) | model |
| bubu-vi | So khớp và sắp xếp tiếng Việt, bỏ dấu khi tìm | không |
| bubu-engine | Bọc IronCalc (UserModel: undo/redo, decisions/0009), tính lại tăng dần, đồ thị phụ thuộc, copy/paste, chèn/xoá hàng cột, sheet, sắp xếp, AutoFilter | model, vi |
| bubu-functions | Bảng test hàm: công thức trên dữ liệu giả và kết quả Excel, mỗi nhóm hàm một file (decisions/0016) | model, engine |
| bubu-xlsx | Đọc ghi xlsx, tiền tố _xlfn., ô gộp, sheet ẩn, autofilter, freeze panes; khi lưu chép lại phần IronCalc bỏ mất (decisions/0008) | model, engine |
| bubu-cli | Công cụ so từng ô với LibreOffice | tất cả |
| app/src-tauri | Lệnh Tauri (set_cell, get_range, open, save...), menu, tự lưu | tất cả crate |

## Ranh giới
- Rust giữ mô hình dữ liệu và tính toán. Frontend chỉ hiển thị và gửi lệnh qua Tauri.
- Grid vẽ bằng canvas, cuộn ảo hoá; nhập liệu qua ô input ẩn đặt đúng vị trí ô đang sửa để gõ Telex/VNI đúng.
- Lưu thưa (sparse). Tham chiếu cả cột (A:A, D7:D1048576) chỉ quét vùng có dữ liệu.
- Giới hạn mục tiêu: 1.048.576 hàng x 16.384 cột.

## Frontend (app/src)
features/grid, features/formula-bar, features/sheet-tabs, features/format, features/menu, features/toolbar, features/clipboard, features/structure, features/data (sắp xếp, lọc), features/context-menu, shared/ui, shared/i18n, styles/tokens.css.

## Kiểm thử
Unit test từng crate; test vòng đọc ghi (mở, lưu, mở lại); so từng ô với LibreOffice trên fixtures/; CI trên macOS aarch64 và Windows.
