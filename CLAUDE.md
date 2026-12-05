# Bubu Excel

App bảng tính thay thế Excel cho sổ sách kế toán, dùng cá nhân. Tauri 2 (Rust) + React/TypeScript/Vite.
Mac M1 (aarch64) và Windows x64. Chạy offline. Giao diện tiếng Việt. Đọc ghi .xlsx không làm hỏng định dạng.

## Đọc gì trước khi làm
- docs/architecture.md: crate nào làm gì, luồng dữ liệu
- docs/stack.md: thư viện và lý do chọn
- docs/plan/00-overview.md rồi file sprint đang làm (docs/plan/sprint-NN.md)
- docs/decisions/: các quyết định đã chốt, không làm ngược lại nếu chưa có quyết định mới
- docs/design/design-tokens.md: màu, font, kích thước

## Quy ước
- Logic bảng tính (mô hình, công thức, xlsx) nằm trong crates/, không viết trong frontend.
- Phụ thuộc một chiều: bubu-model <- bubu-format, bubu-vi <- bubu-engine <- bubu-xlsx, bubu-export <- app. Không phụ thuộc ngược.
- Frontend chia theo tính năng (app/src/features/<tên>/), dùng chung ở app/src/shared/.
- Màu, cỡ chữ lấy từ app/src/styles/tokens.css, không gõ cứng mã màu trong component.
- Mọi chuỗi giao diện tiếng Việt đặt trong app/src/shared/i18n/vi.ts.
- Commit message và comment trong code viết bằng tiếng Anh. Chuỗi giao diện vẫn tiếng Việt (trong vi.ts); tài liệu trong docs/ và CLAUDE.md viết tiếng Việt.
- Hàm mới phải có test so với LibreOffice (bubu-cli compare). Mỗi nhóm hàm một file trong bubu-functions.
- Không commit .xlsx hay fixtures/ (dữ liệu thật của công ty).
- Mỗi sprint làm trên một nhánh riêng, CI xanh rồi mới gộp. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
- Không làm việc của sprint khác. Mỗi file nên dưới khoảng 400 dòng; dài hơn thì tách.
- Cuối mỗi sprint: ngoài cargo test, chạy app/CLI thật để kiểm từng mục "Hoàn thành khi" và báo mục nào chưa đạt.
- Cuối mỗi giai đoạn (sprint 0, 5, 9, 11 theo docs/plan/00-overview.md): test hồi quy lại mục "Hoàn thành khi" của mọi sprint trong giai đoạn đó, báo chức năng nào bị hỏng.
- Xong mỗi sprint, khi đã test đủ và không còn lỗi, Claude tự commit và push nhánh sprint lên, không cần hỏi lại. Còn lỗi hoặc mục "Hoàn thành khi" chưa đạt thì không commit, báo lại trước.

## Bảo mật dữ liệu (bắt buộc)
- Nội dung file Excel thật (fixtures/, file của người dùng) không được rời khỏi máy: không commit, không đưa vào CI, log, issue, PR, artifact hay bất kỳ dịch vụ ngoài nào.
- Khi Claude chạy công cụ trên fixtures/, chỉ in ra số liệu tổng hợp và địa chỉ ô (số sheet, số công thức, ô A1 lệch, kiểu lỗi). Không in giá trị ô, tên sheet, tên khách hàng hay nội dung công thức, vì mọi thứ in ra terminal đều đi vào ngữ cảnh của Claude.
- bubu-cli mặc định chỉ in địa chỉ ô và kiểu lệch; muốn xem giá trị phải bật cờ riêng (ví dụ --show-values), Claude không dùng cờ đó.
- File trung gian sinh từ fixtures (csv, xlsx xuất ra) để trong thư mục tạm, xoá ngay sau khi dùng; test tự động dùng file tự tạo bằng dữ liệu giả.
- App chạy offline: không telemetry, không gửi crash report, CSP của Tauri chặn mọi kết nối mạng. Tính năng cần mạng (tự cập nhật ở sprint 11) chỉ được tải bản cài, không gửi dữ liệu người dùng, và phải có quyết định riêng trong docs/decisions/.
- Trước mỗi commit, kiểm tra không có file .xlsx/.xls/.xlsm/.csv hay dữ liệu thật trong thay đổi.

## Lệnh
- cargo test --workspace
- cd app && npm run tauri dev
- cargo run -p bubu-cli -- compare <file.xlsx>
