# 0007: Hộp thoại mở file và file xlsx tự tạo cho test
Trạng thái: chốt (Sprint 2).

## tauri-plugin-dialog (app/src-tauri)
- Plugin chính thức của Tauri. Hiện hộp thoại chọn file của hệ điều hành (NSOpenPanel trên Mac, IFileDialog trên Windows).
- Chỉ gọi từ Rust (lệnh `open_workbook`). Giao diện không có quyền gọi plugin, nên capabilities không thêm quyền nào. Plugin kéo theo tauri-plugin-fs, nhưng không cấp quyền fs cho giao diện.
- Không dùng mạng, hợp với CSP và mục bảo mật trong CLAUDE.md.

## Mở file
- Nạp bằng `Engine::open_xlsx` ở luồng nền. Trước tiên hiện ngay giá trị Excel đã lưu trong file (file công nợ mở khoảng 100 ms).
- Một luồng khác nạp bản thứ hai và tính lại toàn bộ (khoảng 1,2 giây), rồi thay vào nếu từ lúc mở người dùng chưa sửa ô nào (số `generation` trong AppState).
- Nếu người dùng đã sửa thì bỏ bản đó: ô bị sửa, ô phụ thuộc và ô luôn tính lại đã được tính lại tăng dần.
- Xong thì gửi sự kiện `workbook-recalculated` để giao diện tải lại.

## rust_xlsxwriter (dev-dependency của bubu-engine)
- Đã có trong docs/stack.md (dự phòng ghi xlsx). Sprint 2 chỉ dùng trong test để tạo file xlsx bằng dữ liệu giả (crates/bubu-engine/tests/open_xlsx.rs), không dùng fixtures/.
- Đặt `BUBU_KEEP_SAMPLE=<đường dẫn>` để giữ file mẫu rồi chạy `bubu-cli compare` so với LibreOffice. Kết quả Sprint 2: khớp hết, trừ 2 ô tham chiếu vòng tròn (xem 0006).

## Tự kiểm so với Excel khi mở file
- Ngay sau khi nạp file, app chụp giá trị Excel đã lưu của mọi ô công thức. Sau khi tính lại ở chế độ nền, app so từng ô (`Engine::saved_formula_values`, `compare_with_saved`).
- Bỏ qua: ô dùng TODAY, NOW, RAND, RANDBETWEEN và mọi ô phụ thuộc gián tiếp vào chúng (lấy theo đồ thị phụ thuộc). Bỏ qua cả sai số số thực: lệch tương đối dưới 1e-12 **và** tuyệt đối dưới 0,001. Lệch 0,01 trở lên luôn bị báo, kể cả với số hàng nghìn tỷ.
- Có ô lệch thì thanh trạng thái hiện "⚠ N ô tính khác Excel". Bấm vào sẽ thấy bảng gồm ô, giá trị Excel lưu và giá trị app tính (tối đa 500 dòng). Bấm một dòng để nhảy tới ô đó. Mọi thứ chỉ hiện trên máy người dùng.
- `bubu-cli recalc` in số ô lệch của bước tự kiểm này, chỉ in địa chỉ ô. Với 2 file mẫu: 0 ô.
- Chỉ kiểm được lúc mở file. Sau khi người dùng sửa thì không còn giá trị Excel để so.

## Lệnh Tauri chạy ngoài luồng giao diện
Lệnh Tauri viết dạng hàm thường thì chạy trên luồng chính, nên khi đang đọc dữ liệu sheet lớn, cú click (ví dụ bấm tab sheet) bị chậm hoặc mất. Vì vậy mọi lệnh đều khai báo `#[tauri::command(async)]` để chạy trên luồng nền. Mutex của engine vẫn giữ thứ tự.
