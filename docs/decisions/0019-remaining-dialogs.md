# 0019: Các hộp thoại còn thiếu (Sprint 9)

## Bối cảnh
Sprint 9 có mục "hoàn thiện hộp thoại còn thiếu: xoá sheet, khôi phục, tính lại, file lỗi". So với bảng thông báo ở docs/features.md (nhóm 9), lúc bắt đầu Sprint 9 app đã có: công thức sai cú pháp, tham chiếu vòng tròn, sheet không tồn tại, xoá sheet đang được dùng, không mở được file, không lưu được, đóng khi chưa lưu. Hộp thoại lưu của hệ điều hành đã tự hỏi khi ghi đè file trùng tên.

## Quyết định
- **File có phần app chưa giữ được.** Lúc mở file, `bubu_xlsx::unsupported_parts` đếm các phần mà lưu sẽ làm mất: biểu đồ, ảnh/hình vẽ, ghi chú, bảng (Table), PivotTable, liên kết tới file khác, macro, khoá sheet. Chỉ đọc tên phần trong gói xlsx, không đọc nội dung ô. Khi bấm Lưu đè lên file đó, app cảnh báo với ba nút: Lưu bản sao (mặc định), Vẫn lưu, Huỷ. Đã lưu một lần (đè hoặc bản sao) thì không hỏi lại, vì file đang mở không còn các phần đó. Lưu thành (⇧⌘S) không hỏi, vì file gốc vẫn còn nguyên.
- **Xuất PDF/CSV không ghi được file.** Lệnh xuất trả lỗi `write-failed`. App báo "Không ghi được file", có nút Chọn nơi khác để mở lại hộp chọn chỗ lưu.
- **Khôi phục sau khi tắt đột ngột:** không làm, theo decisions/0012.
- **Tính lại lâu, nút Huỷ:** không làm. Lúc mở file, tính lại toàn bộ chạy ở luồng nền, giá trị Excel lưu sẵn hiện ngay và thanh trạng thái báo "Đang tính lại…". Lâu nhất đo được là 95 ms trên file giả 112.000 công thức (docs/perf.md). Sửa một ô thì tính lại một phần, lâu nhất 41 ms. Không có lượt tính nào đủ lâu để cần huỷ.
- **Không mở được file, nút "Mở bản chỉ đọc":** không làm. File hỏng thì engine không đọc được gì để hiện, kể cả chỉ đọc. Hộp thoại chỉ có nút Đóng và nói rõ file gốc không bị thay đổi.
- Chuỗi của hộp thoại chuyển sang `app/src/shared/i18n/alerts.ts`, được `vi.ts` nhập vào thành `vi.alerts`, để vi.ts dưới 400 dòng.

## Hệ quả
- File mẫu thật không có phần nào trong danh sách trên, nên lưu không hiện cảnh báo.
- Muốn giữ biểu đồ, ảnh... khi lưu thì phải chép các phần đó từ file gốc như `restore_dropped` đang làm với thiết lập trang. Việc này để sau, cần quyết định riêng.
