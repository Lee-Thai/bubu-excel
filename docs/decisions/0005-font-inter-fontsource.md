# 0005: Nhúng font Inter bằng @fontsource/inter
Trạng thái: chốt (Sprint 1).
- Font Inter (design-tokens) phải chạy offline và đủ dấu tiếng Việt. Gói @fontsource/inter (OFL) có sẵn file woff2 theo từng bảng chữ; app chỉ nhập latin, latin-ext, vietnamese cho 4 độ đậm 400-700 (app/src/styles/fonts.css). Vite đóng gói font vào bản cài, không tải từ mạng, hợp với CSP font-src 'self'.
- Lưới canvas vẽ lại khi document.fonts.ready để chữ không đổi font giữa chừng.
- Dùng thêm vitest (đã có trong docs/stack.md) cho test frontend, chạy trong CI.
