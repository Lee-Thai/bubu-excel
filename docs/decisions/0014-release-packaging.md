# 0014: Đóng gói, phát hành, mở file bằng double-click
Trạng thái: chốt (Sprint 5).

## Bản cài
- Mac M1: `.dmg` (aarch64-apple-darwin). Windows x64: `.exe` cài bằng NSIS. Không làm bản Intel Mac hay MSI.
- Icon: `app/src-tauri/icons/` sinh từ `docs/design/assets/bubu-icon.png` bằng `npm run tauri icon` (đã có từ Sprint 0, gồm `icon.icns` và `icon.ico`).
- Chưa ký số (không có Apple Developer ID hay chứng chỉ Windows): lần đầu mở phải bấm "Mở dù sao" / "Run anyway", xem `docs/huong-dan-cai-dat.md`.

## release.yml (`.github/workflows/release.yml`)
- Gắn tag `v*` (ví dụ `v0.1.0`): build trên macos-latest và windows-latest, đính .dmg và .exe vào một bản phát hành **nháp**; chủ dự án tự kiểm rồi mới công bố.
- Pull request sửa release.yml, tauri.conf.json hoặc icon, hoặc chạy tay: chỉ build, bản cài lưu thành artifact 14 ngày để thử.
- Chỉ build từ mã nguồn; không có file người dùng hay fixtures/ trong quá trình này.
- Số phiên bản lấy từ `version` trong tauri.conf.json, phải khớp tag.

## Mở file .xlsx bằng double-click
- `bundle.fileAssociations` đăng ký đuôi xlsx, xlsm (vai trò Editor). macOS ghi vào Info.plist; NSIS ghi registry khi cài.
- Windows truyền đường dẫn qua dòng lệnh; macOS gửi sự kiện `RunEvent::Opened` (cả khi app đang chạy). `app/src-tauri/src/file_assoc.rs` giữ đường dẫn đến khi frontend lấy (`take_pending_open`), nên file tới trước khi giao diện tải xong vẫn được mở.
- Trên Windows mỗi lần double-click khi app đang chạy sẽ mở thêm một cửa sổ app riêng (chưa dùng plugin single-instance).
