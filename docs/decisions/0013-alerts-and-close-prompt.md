# 0013: Hộp thoại thông báo, kiểm công thức, hỏi lưu khi đóng
Trạng thái: chốt (Sprint 5).

## Hộp thoại (artboard docs/design/reference/Alerts.dc.html)
- Một component chung `app/src/features/alerts/AlertDialog.tsx`, kho trạng thái `app/src/shared/state/alerts.ts`: `showAlert()` trả về nút được bấm (Esc = huỷ). Mỗi lúc một hộp thoại, cái sau xếp hàng chờ. Khi hộp thoại mở, phím tắt của app bị chặn.
- Các tình huống (`app/src/shared/state/workbookAlerts.ts`):
  - Công thức sai cú pháp: không ghi vào ô. "Sửa lại" mở lại ô với công thức vừa gõ, "Huỷ" bỏ. Ô chọn ở lại ô đó.
  - Thiếu sheet (`'T11'!A1` mà không có sheet T11): không ghi vào ô; "Đồng ý" mở lại ô để sửa tên sheet (Esc để bỏ).
  - Tham chiếu vòng tròn: vẫn ghi (như Excel, ô hiện #CIRC!), báo cảnh báo; "Xem ô liên quan" chuyển tới ô đó.
  - Không mở được file: file chỉ được đọc nên không bao giờ bị thay đổi; workbook đang mở giữ nguyên.
  - Không lưu được file: "Lưu bản sao" mở hộp thoại Lưu thành.
  - Lỗi khác: hộp thoại "Có lỗi xảy ra" kèm thông báo từ Rust.
- Lệch so với artboard:
  - Bỏ nút "Mở bản chỉ đọc": file hỏng thì engine không đọc được nên không có gì để xem.
  - Thông báo công thức sai không nêu vị trí lỗi: vị trí parser IronCalc trả về không đáng tin (thường là 0).

## Kiểm công thức trước khi ghi
- Patch `vendor/patches/0005-parse-formula-without-writing.patch`: thêm `Model::parse_formula` (chỉ đọc), tự thêm dấu `)` còn thiếu giống lúc ghi ô (`=SUM(A1` vẫn hợp lệ, như Excel).
- `Engine::check_input` (`crates/bubu-engine/src/problem.rs`) duyệt cây công thức tìm lỗi cú pháp hoặc tham chiếu tới sheet không tồn tại. Lệnh `set_cell` gọi nó trước, có vấn đề thì không ghi và không tạo bước undo. Hàm lạ (`=FOO(1)`) vẫn ghi và hiện #NAME? như Excel.

## Hỏi lưu khi đóng hoặc thoát (`app/src-tauri/src/close.rs`)
- Nút đóng cửa sổ, Alt+F4, ⌘W: sự kiện `CloseRequested`; còn thay đổi chưa lưu thì chặn lại và báo frontend hỏi.
- ⌘Q trên macOS: mục Quit mặc định thoát ngay không chặn được (tao không có `applicationShouldTerminate`), nên menu app được thay mục Quit bằng mục "Thoát Bubu Excel" (⌘Q) đi qua cùng đường hỏi.
- "Lưu" lưu xong mới thoát (Lưu thành bị huỷ hoặc lưu lỗi thì không thoát); "Không lưu" thoát; "Huỷ"/Esc ở lại.
- Mở file khác (⌘O hoặc double-click file) khi còn thay đổi chưa lưu cũng hỏi như vậy.

## Giới hạn
- Tắt máy (shutdown/log out) trên macOS đi qua `applicationWillTerminate` nên không chặn được; Windows tắt máy gửi đóng cửa sổ nên vẫn hỏi nhưng hệ điều hành có thể ép tắt. Không có tự lưu (xem 0012).
