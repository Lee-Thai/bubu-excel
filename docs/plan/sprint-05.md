# Sprint 5: Tiếng Việt, thông báo, đóng gói

Mục tiêu: app an toàn để dùng thật và cài được bằng một cú click.

## Việc cần làm
- Giao diện tiếng Việt đầy đủ (chuỗi trong shared/i18n/vi.ts); kiểm tra sắp xếp, tìm kiếm, hàm văn bản với chữ có dấu.
- Hộp thoại thông báo theo artboard Alerts: công thức sai, vòng tròn, thiếu sheet, không mở được file, không lưu được, hỏi lưu khi đóng hoặc thoát (nút đóng cửa sổ, Cmd+Q, Alt+F4, tắt máy).
- Mở file hỏng không ghi đè file gốc. (Tự lưu nền và khôi phục sau khi tắt đột ngột: bỏ theo quyết định của chủ dự án ngày 04/12/2026, xem decisions/0012.)
- Chuyển icon PNG sang .icns và .ico; viết release.yml tạo .dmg (aarch64) và .exe (NSIS) khi gắn tag.
- Gắn liên kết file .xlsx để double-click mở bằng app; viết hướng dẫn mở lần đầu (Mở dù sao / Run anyway).

## Hoàn thành khi
cài được từ .dmg trên Mac M1 và .exe trên Windows; đóng khi chưa lưu thấy hỏi lưu. Mốc cuối Giai đoạn 1: dùng app cho sổ sách thật một tuần song song Excel hoặc LibreOffice, ghi lỗi để đưa vào Sprint 6.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
