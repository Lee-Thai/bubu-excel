# 0008: Định dạng ô và lưu xlsx
Trạng thái: chốt (Sprint 3).

## Thư viện mới
- **zip 9 và quick-xml 0.42 (bubu-xlsx):** đọc thẳng các phần XML trong gói xlsx mà IronCalc không giữ. Chỉ đọc và ghi file trên máy, không dùng mạng.
- **serde (bubu-model):** để `CellStyle` và `StylePatch` đi qua lệnh Tauri dạng JSON (camelCase).
  - Trong `StylePatch`, `Option<Option<..>>` phân biệt "không đổi" với "xoá" (ví dụ bỏ màu nền).
- **rust_xlsxwriter (dev-dependency của bubu-xlsx):** tạo file mẫu giả cho test round-trip (`crates/bubu-xlsx/tests/save_roundtrip.rs`).

## Lưu file
- Engine xuất xlsx vào bộ nhớ (IronCalc export).
- Sau đó `restore_dropped` chép lại từ file gốc những phần IronCalc bỏ mất:
  - autoFilter, pageSetup, pageMargins, printOptions, headerFooter;
  - sheetPr (màu tab, fit-to-page) và sheetFormatPr (rộng cột / cao hàng mặc định).
- Các phần này được ghép theo tên sheet, rồi chèn đúng thứ tự schema.
- **Không giữ** printerSettings (file nhị phân của máy in). Excel mở vẫn bình thường, chỉ mất cài đặt riêng của máy in.
- Ghi an toàn: ghi ra file tạm `.~<tên>.saving` cùng thư mục, rồi đổi tên đè lên file đích. Nếu lỗi giữa chừng thì file cũ còn nguyên.
- File `.xlsm` luôn đi qua "Lưu thành", vì IronCalc không giữ macro.
- "Lưu thành" dùng hộp thoại lưu của hệ điều hành. Hộp thoại này tự hỏi khi ghi đè file có sẵn.
- `bubu-cli roundtrip <file>` lưu rồi mở lại để so giá trị, công thức, định dạng, bố cục và số thành phần xlsx. Sau đó nó so thêm với LibreOffice. Lệnh chỉ in số liệu tổng hợp và địa chỉ ô.

## Đơn vị kích thước giống Excel
- Rộng cột (ký tự) → px theo công thức: `trunc(((256·w + trunc(128/7)) / 256) · 7)`. Ví dụ 9,140625 → 64 px.
- Chiều ngược: `w = trunc(px·256/7)/256`.
- Cao hàng: `px = round(pt·96/72)`. Mặc định cột 64 px, hàng 20 px.
- Vừa ô hay hiện ####: tính theo số đo Calibri 11 (chữ số rộng 7 px), chỗ trống = rộng cột − 5 px.
  - Số ở dạng General thì bớt số lẻ, rồi chuyển sang dạng khoa học (1.23E+08).
  - Các định dạng khác thì hiện ####.
  - Font vẽ trên lưới rộng hơn Calibri thì chữ được nén ngang, để kết quả giống Excel.
- Chữ tràn sang ô trống bên cạnh. Ô có bật xuống dòng thì hàng tự cao lên, nhưng **chỉ cao thêm, không tự thấp lại**.
- Khi sửa nội dung ô, hàng đã có chiều cao đặt tay hoặc lưu sẵn trong file thì giữ nguyên, giống Excel.
- Riêng lúc người dùng **bật** xuống dòng (nút trên thanh công cụ hoặc hộp thoại), mọi hàng trong vùng chọn đều cao thêm cho đủ chữ, kể cả hàng có chiều cao đặt sẵn. Excel thì không làm vậy, nhưng nếu không giãn thì chữ bị cắt mất.

## Định dạng số
- Dùng formatter của IronCalc với locale "en" (1,234.50). Sprint 3 không đổi sang dấu kiểu Việt Nam, vì file Excel của công ty đang hiện theo kiểu này.
- `*X` (lấp đầy) trong định dạng kế toán được đánh dấu bằng ký tự `\u{1}`. Lưới vẽ phần chữ trước dấu sát trái và phần sau sát phải, giống Excel.

## Hỏi xác nhận
- `window.confirm` trong webview của Tauri trên Mac không hiện gì và tự trả lời "có". Vì vậy các câu hỏi (ví dụ gộp ô sẽ mất dữ liệu) đi qua lệnh `ask_confirm`. Lệnh này hiện hộp thoại của hệ điều hành bằng tauri-plugin-dialog. Không được dùng `window.confirm`, `alert` hay `prompt` trong giao diện.

## Click trên thanh công cụ và menu
- Thanh công cụ, menu và thanh trạng thái chặn `mousedown` để lưới giữ focus bàn phím. Trong webview của Mac, khi đó sự kiện `click` đôi khi bị mất, nên phải bấm hai lần (giống lỗi tab sheet ở Sprint 2).
- `app/src/shared/ui/pressClick.ts`: nhấn và nhả chuột trên cùng một nút thì tính là một lần bấm. Ta tự gọi `click()` lúc nhả chuột, và bỏ qua `click` gốc nếu nó vẫn đến, để không chạy hai lần.
- Vùng nào chặn `mousedown` thì dùng `pressClick` thay cho `preventDefault`.

## Mã định dạng số
- Định dạng số mới nhận mã từ 164 trở lên (patch 0002, xem 0006).
- "General" viết hoa hay thường đều được đổi về định dạng có sẵn số 0, không lưu thành định dạng tự tạo.

## Giới hạn đã biết
- Định dạng đặt cho cả cột hoặc cả hàng (style cấp cột/hàng) chưa được vẽ trên ô trống (ví dụ màu nền cả hàng chỉ hiện ở ô có dữ liệu). Ô có giá trị vẫn hiện đúng.
- Áp định dạng cho cả cột hoặc cả hàng: các ô đang dùng được định dạng (tối đa 2 triệu ô), và từ Sprint 4 chính hàng/cột cũng nhận style nên ô gõ sau cũng có định dạng đó.
- Từ Sprint 4, autoFilter không chép từ file gốc nữa mà ghi theo cài đặt trong engine (decisions/0011).
- Kéo điền (fill handle) một ô chữ như "Tháng 1" không tăng số (giới hạn của IronCalc); chọn hai ô "1", "2" rồi kéo thì tăng đúng.
