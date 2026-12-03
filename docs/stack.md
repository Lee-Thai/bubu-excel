# Thư viện và công cụ

Trạng thái: đề xuất. Chốt hoặc đổi sau Sprint 0 (engine) và Sprint 8 (PDF). Ghi thay đổi vào docs/decisions/.

## Rust
| Thư viện | Dùng cho | Lý do chọn | Crate dùng |
| --- | --- | --- | --- |
| tauri 2 | Khung app, menu, hộp thoại file, đóng gói .dmg/.exe | Một codebase cho Mac và Windows, bản cài nhỏ | app/src-tauri |
| tauri-plugin-dialog | Hộp thoại mở file (gọi từ Rust) | Plugin chính thức, xem decisions/0007 | app/src-tauri |
| tauri-plugin-clipboard-manager | Copy/dán qua clipboard hệ thống (gọi từ Rust) | Plugin chính thức, xem decisions/0010 | app/src-tauri |
| ironcalc | Engine công thức, đọc ghi xlsx | Rust thuần, MIT/Apache, khoảng 497 hàm. Đã chốt (decisions/0002); ironcalc_base chép trong vendor/ có sửa (decisions/0006) | bubu-engine |
| calamine | Đọc xlsx (dự phòng) | Đọc nhanh, ổn định | bubu-xlsx |
| rust_xlsxwriter | Ghi xlsx (dự phòng); tạo file mẫu giả cho test | Ghi đầy đủ định dạng | bubu-xlsx; dev-dependency bubu-engine, bubu-xlsx |
| zip, quick-xml | Chép lại phần xlsx IronCalc bỏ mất khi lưu (autoFilter, in ấn, màu tab...) | Nhẹ, Rust thuần, xem decisions/0008 | bubu-xlsx |
| serde, serde_json | Truyền dữ liệu Rust <-> giao diện | Chuẩn của Tauri | app/src-tauri; serde ở bubu-model (kiểu định dạng ô) |
| unicode-normalization | Bỏ dấu tiếng Việt khi tìm kiếm (chưa dùng; sắp xếp ở Sprint 4 dùng bảng chữ riêng, decisions/0011) | Chuẩn hoá NFC/NFD đúng | bubu-vi |
| chrono | Ngày giờ (TODAY, DATE, EOMONTH, DATEDIF) | Phổ biến, đầy đủ | bubu-functions |
| csv | Xuất CSV (UTF-8 có BOM) | Nhẹ | app/src-tauri |
| thiserror | Định nghĩa lỗi | Gọn, rõ | mọi crate |
| criterion | Đo hiệu năng | Dùng ở Sprint 6 | dev-dependency |
| PDF | Xuất PDF giữ font tiếng Việt | Chưa chốt: in từ webview hoặc thư viện như printpdf. Quyết ở Sprint 8 | app |

## Frontend
| Thư viện | Dùng cho | Lý do |
| --- | --- | --- |
| React, TypeScript, Vite | Giao diện | Phổ biến, dễ nhờ Claude Code viết và sửa |
| zustand | Trạng thái giao diện | Nhẹ, ít code |
| Canvas 2D thuần | Vẽ lưới | Mượt với hàng chục nghìn dòng; không phụ thuộc thư viện lưới |
| Inter (bản tiếng Việt, nhúng sẵn) | Font | Chạy offline, đủ dấu |
| vitest | Test frontend | Đi cùng Vite |

## Công cụ ngoài
- LibreOffice chạy dòng lệnh: so từng ô trong bubu-cli compare.
- GitHub Actions: build và test Mac aarch64 và Windows x64, tạo bản cài khi gắn tag.

## Nguyên tắc
Ít phụ thuộc. Thêm thư viện mới phải ghi lý do vào docs/decisions/. Không dùng thư viện chỉ để tiết kiệm vài chục dòng code.
