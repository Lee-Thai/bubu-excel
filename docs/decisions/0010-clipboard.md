# 0010: Clipboard hệ thống
Trạng thái: chốt (Sprint 4).

## Thư viện mới
- **tauri-plugin-clipboard-manager 2**: plugin chính thức của Tauri. Chỉ gọi từ Rust (không mở quyền clipboard cho JavaScript). Chỉ đọc/ghi clipboard trên máy, không dùng mạng.

## Làm gì
- Copy ghi hai dạng cùng lúc:
  - văn bản tách bằng Tab (TSV), giá trị đã định dạng như trên màn hình;
  - HTML bảng, ô số có `sdval`/`sdnum` để LibreOffice nhận đúng số (không bị đọc lại từ chữ đã định dạng), ô chữ có `sdnum="…;@"` để "01234" vẫn là chữ.
- Đã thử với LibreOffice (bộ lọc HTML của Calc): số giữ nguyên giá trị, chữ có số 0 đầu vẫn là chữ.
- Engine nhớ vùng vừa copy (`held`). Khi dán mà chữ trong clipboard đúng bằng chữ đã copy thì dán nội bộ: giữ công thức (dời tham chiếu tương đối), định dạng, và hỗ trợ Dán đặc biệt (giá trị / công thức / định dạng). Ngược lại thì dán chữ từ ứng dụng khác.
- Vùng đích là bội số kích thước vùng copy thì dán lặp lại. Cắt (cut) chỉ dán một lần, sau đó quên vùng đã cắt.
- Khung nét đứt quanh vùng đã copy; Esc hoặc sửa ô thì bỏ khung.

## Bảo mật
Clipboard là chỗ người dùng tự đưa dữ liệu ra ngoài app; app không gửi đi đâu khác. Không log nội dung clipboard.
