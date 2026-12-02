# 0003: Grid vẽ canvas + ô input ẩn
Trạng thái: chốt. Canvas cho cuộn mượt hàng chục nghìn dòng. Canvas tự bắt phím sẽ hỏng IME tiếng Việt, nên nhập liệu qua input thật đặt đúng vị trí ô.

## Kết quả spike Sprint 0 (2026-12-02, macOS M1)
Màn hình thử ở app/src/features/ime-spike: lưới canvas 4x4, `<input>` thật đặt đúng trên ô đang chọn.
- Gõ thử "Nguyễn Văn Toàn", "Anh dang làm việc" bằng bộ gõ của người dùng: dấu đúng, chuỗi lưu ra ở chuẩn NFC, Enter không cắt chữ cuối, phím đầu tiên khi chưa vào chế độ sửa vẫn đi qua bộ gõ.
- Số sự kiện composition = 0: bộ gõ này sửa chữ bằng cách xoá rồi gõ lại (kiểu EVKey/OpenKey/Unikey), không dùng marked text. Code vẫn chặn Enter khi đang composition cho bộ gõ có sẵn của macOS.
- Chưa thử: bộ gõ Telex có sẵn của macOS (có composition), Windows (Unikey/EVKey). Thử lại khi làm lưới thật ở Sprint 1 và gõ tiếng Việt ở Sprint 5.

## Sprint 1 (2026-12-02)
- Lưới thật ở app/src/features/grid: canvas vẽ phần nhìn thấy, lớp div cuộn phía trên nhận chuột, ô input ẩn nằm trên ô đang chọn nhận phím và bộ gõ.
- Trình duyệt giới hạn kích thước phần tử cuộn, nên khi sheet cao hơn 10 triệu px thì thanh cuộn được co theo tỉ lệ; lăn chuột vẫn cuộn đúng 1:1.
- Một lần vẽ khoảng 0,3 ms (Chrome, M1, 100.000 hàng), tải một khối ô khoảng 2 ms. Người dùng đã thử trên app thật: gõ Telex và cuộn 100.000 hàng mượt.
- WebView macOS đôi khi không gửi mouseup: kéo chọn tự dừng khi chuột không còn được giữ.
