# 0017: Định dạng có điều kiện, kiểm tra dữ liệu, tìm/thay thế, cảnh báo khoá không khớp
Trạng thái: chốt (Sprint 7).

## Định dạng có điều kiện (CF)
- Dùng phần CF có sẵn của IronCalc 0.9.1: đọc/ghi xlsx, tính quy tắc, thêm/xoá có undo. Engine chỉ bọc lại (`bubu-engine/src/cond_format.rs`) và đổi sang kiểu `bubu-model` `CondRule` (trùng lặp, không trùng, so sánh, công thức, thanh dữ liệu, "khác" cho các loại hộp thoại chưa sửa được như thang màu, biểu tượng).
- Ô được vẽ bằng `cell_look`: style đã áp CF, kèm thanh dữ liệu nếu có. Lệnh `get_range` trả thêm `bar`.
- Patch `vendor/patches/0009-lookup-misses-and-cf-used-area.patch`: khi tính CF, vùng của mỗi quy tắc chỉ xét đến hàng/cột cuối có dữ liệu (file mẫu 2 có quy tắc phủ khoảng 1 triệu ô). Chỉ cắt mép dưới/phải để giữ mốc của công thức tương đối; không cắt quy tắc "ô trống" và "không lỗi" vì chúng khớp ô trống.
- Tính lại một phần (`evaluate_cells`) không tính lại CF, nên engine tính lại CF sau mỗi lần sửa ô (trên file công nợ: trung vị 0,7 ms, lâu nhất 18,8 ms). Kết quả khớp tính lại toàn bộ.

## Kiểm tra dữ liệu
- IronCalc không có. Quy tắc giữ trong engine theo sheet id (`bubu-engine/src/validation.rs`), đọc từ `<dataValidations>` khi mở và ghi lại khi lưu (`bubu-xlsx/src/validations.rs`), đặt đúng chỗ trong XML (sau conditionalFormatting, trước hyperlinks).
- Undo dùng nhãn trong bước lịch sử như AutoFilter (decisions/0011). Chèn/xoá hàng cột dời vùng của quy tắc.
- Patch `vendor/patches/0010-formula-evaluation-for-data-validation.patch`: thêm `Model::user_input_value` (giá trị của một chuỗi gõ vào, như khi gõ vào ô) và `Model::evaluate_formula_at` (tính một công thức tại một ô mà không ghi vào ô) để kiểm giới hạn dạng công thức, nguồn danh sách dạng vùng và quy tắc tuỳ chỉnh.
- Khi gõ: `set_cell` kiểm trước khi ghi. Kiểu "Dừng" thì không ghi; "Cảnh báo"/"Thông tin" thì hỏi, người dùng đồng ý thì gửi lại với `force`. Quy tắc tuỳ chỉnh (công thức) được kiểm sau khi ghi; sai thì hoàn tác.
- Giới hạn (giống Excel hoặc để sau):
  - Công thức gõ vào ô chỉ bị kiểm với quy tắc tuỳ chỉnh.
  - Dán, điền bằng kéo, thay thế không bị kiểm (Excel cũng không kiểm khi dán).
  - Công thức nguồn của danh sách không tự dời khi chèn hàng.
  - Quy tắc Excel 2010+ lưu trong `<extLst>` (x14, nguồn danh sách ở sheet khác) chưa đọc và hiện bị bỏ khi lưu (`<extLst>` không nằm trong danh sách phần tử được chép lại). Hai file mẫu không có quy tắc x14 nên chưa ảnh hưởng; cần xử lý khi gặp file có x14.
  - Trong xlsx, `showDropDown="1"` nghĩa là ẨN nút ▾; code đã đảo nghĩa khi đọc/ghi.
  - Hoàn tác giá trị sai của quy tắc tuỳ chỉnh để lại một bước "làm lại".

## Tìm và thay thế
- So khớp ở `bubu-vi/src/search.rs`: có thể bỏ qua hoa thường và bỏ qua dấu ("duc" tìm được "Đức"), nhận cả chữ dựng sẵn lẫn chữ tổ hợp (e + dấu rời).
- "Công thức" tìm trong nội dung đã gõ; "Giá trị hiển thị" tìm trong chữ hiện trên ô. Thay thế luôn làm trên nội dung đã gõ, là một bước undo; ô chữ vẫn giữ là chữ ("KH001" bỏ "KH" thành chữ "001", không thành số 1). Công thức sau khi thay mà sai cú pháp hoặc trỏ tới sheet không có thì bỏ qua và báo số ô bỏ qua. IronCalc tự sửa nhiều công thức hỏng (thiếu ngoặc...), nên chỉ những lỗi nó không sửa được mới bị bỏ qua.
- Phím tắt: ⌘F / Ctrl+F; Thay thế ⌃H trên Mac (⌘H là ẩn app), Ctrl+H trên Windows.

## Cảnh báo khoá không khớp
- Patch 0009: trong lượt tính, VLOOKUP/HLOOKUP/MATCH/XLOOKUP tìm chính xác mà không thấy khoá thì ghi lại ô công thức đó (`Model::lookup_misses`). Tính lại ô thì xoá ghi nhận cũ của ô.
- Không tính: tra cứu xấp xỉ (sắp xếp). Vẫn tính khi công thức bọc trong IFNA/IFERROR, vì đó chính là trường hợp cần cảnh báo.
- Khoá rỗng cũng tính là không khớp (patch 0011). Ban đầu bỏ qua khoá rỗng vì nghĩ tới các dòng soạn sẵn chưa nhập mã, nhưng Excel trả #N/A cho khoá rỗng, và một dòng có số tiền mà thiếu mã là lỗi cần thấy. Dòng soạn sẵn hoàn toàn trống thì sẽ bị tô; nếu thấy phiền thì sau này có thể chỉ tính dòng có dữ liệu khác ngoài công thức.

## Tra cứu chính xác với ô trống (patch 0011)
- IronCalc cho khoá rỗng khớp ô trống đầu tiên của cột tra cứu (VLOOKUP trả 0 hoặc giá trị của dòng trống), và khoá 0 cũng khớp ô trống. Excel và LibreOffice thì khoá rỗng luôn ra #N/A, ô trống không khớp khoá nào.
- Sửa `exact_match` (VLOOKUP/HLOOKUP tìm chính xác): khoá rỗng không tìm thấy gì, ô trống không khớp khoá số hay TRUE/FALSE. MATCH(..., 0) với khoá rỗng vốn đã trả #N/A, giờ ghi nhận thêm là không khớp. XLOOKUP giữ nguyên.
- Kiểm bằng file giả 8 công thức (khoá rỗng, khoá 0, cột có ô trống, cả cột, HLOOKUP, MATCH, chuỗi rỗng) so với LibreOffice: trước khi sửa lệch 6 ô, sau khi sửa 0 ô.
- Lưới tô nền các dòng đó (màu `--warn-bg`, vạch `--warn` ở số hàng); thanh trạng thái hiện "N dòng không khớp khoá", bấm để tới dòng tiếp theo (menu Dữ liệu cũng có).
- Khi vừa mở file, app hiện giá trị Excel đã lưu; cảnh báo có sau khi tính lại nền xong.

## Kết quả trên file mẫu 2 (`bubu-cli inspect`, chỉ in số đếm)
- 4 quy tắc CF trùng lặp; hiện không có giá trị trùng (đã kiểm độc lập). Chép một giá trị sang ô khác trong vùng thì đúng 2 ô được tô; xoá đi thì về 0.
- 56 dòng / 572 ô không khớp khoá, khớp với cách đếm độc lập (viết lại thành `AND(ISNA(VLOOKUP(k,...)),k&""<>"")`).
- Lưu rồi mở lại: giữ đủ 4 quy tắc CF.
