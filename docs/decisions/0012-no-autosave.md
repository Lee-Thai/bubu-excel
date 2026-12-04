# 0012: Không làm tự lưu nền và khôi phục
Trạng thái: chốt (Sprint 5, 04/12/2026, theo quyết định của chủ dự án).

## Bối cảnh
Kế hoạch Sprint 5 có mục "tự lưu nền và khôi phục sau khi tắt đột ngột". Muốn làm thì app phải ghi bản nháp định kỳ (cạnh file gốc hoặc trong thư mục dữ liệu của app) và mỗi file mở ra sẽ có một bản nháp riêng.

## Quyết định
- Bỏ tự lưu nền và khôi phục. Không ghi bản nháp nào ra đĩa ngoài lúc người dùng bấm Lưu.
- Giữ lời hỏi "Lưu thay đổi trước khi đóng?" khi đóng cửa sổ, thoát app hoặc mở file khác lúc còn thay đổi chưa lưu (xem 0013).

## Hệ quả
- Tắt đột ngột (mất điện, app bị kill) thì mất phần chưa lưu. Người dùng cần bấm ⌘S/Ctrl+S thường xuyên.
- Không có file nháp chứa dữ liệu kế toán nằm rải rác trên máy.
- Mục "thử tắt đột ngột thấy hỏi khôi phục" được bỏ khỏi "Hoàn thành khi" của Sprint 5.
