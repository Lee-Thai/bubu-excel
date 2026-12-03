# 0009: Undo/redo qua UserModel của IronCalc
Trạng thái: chốt (Sprint 4).

## Vì sao
Undo nhiều bước cần biết mỗi lệnh đổi những gì. IronCalc đã có `UserModel`: mọi sửa đổi đi qua nó đều được ghi thành `Diff` để hoàn tác. Tự viết lại phần này thì dài và dễ sai, nhất là với chèn/xoá hàng cột và xoá sheet.

## Làm gì
- `Engine` bọc `UserModel<'static>`. Tính toán tự động của IronCalc bị tắt; engine vẫn tự tính lại tăng dần như trước (0006).
- Mỗi lệnh từ giao diện là **một bước undo**: `edit_engine` trong app bọc lệnh trong `Engine::grouped`. Lịch sử giữ tối đa 200 bước (`MAX_UNDO_STEPS`), bước cũ hơn bị bỏ.
- Trước khi undo/redo, engine hỏi bước đó đổi ô nào (`undo_effect`/`redo_effect`) để tính lại đúng chỗ. Bước có chèn/xoá hàng cột hay sheet thì tính lại toàn bộ.
- Đổi chiều cao hàng do tự giãn chữ xuống dòng không phải là một bước undo, chỉ chiều cao người dùng đặt mới tính.

## Patch 0003 (`vendor/patches/0003-user-model-history-clipboard-tags.patch`)
- `History`: nhóm nhiều sửa đổi thành một bước (`begin_group`/`end_group`), giới hạn số bước, bỏ danh sách rỗng.
- File mới `user_model/bubu.rs`:
  - đặt cả style của ô, của hàng hoặc cột, trong một bước;
  - copy/paste một vùng cho trước thay vì vùng đang chọn của IronCalc;
  - xoá hàng/cột/sheet mà undo trả lại cả công thức đã thành #REF! (bản gốc không trả lại);
  - **nhãn (tag)** trong bước undo: `Diff::Tag { id }` không đổi gì trong model. Engine giữ trạng thái riêng ngoài model (cài đặt AutoFilter) theo nhãn và khôi phục khi undo/redo.
- `autofill.rs`: không tự tính toàn bộ khi đang tắt tính tự động.

## Đã cân nhắc
- Chụp lại toàn bộ workbook mỗi bước: tốn bộ nhớ với file lớn (file công nợ hàng chục MB).
- Tự ghi log thay đổi trong bubu-engine: phải tự xử lý chèn/xoá/di chuyển, trùng việc IronCalc đã làm.
