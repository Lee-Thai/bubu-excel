# 0018: In, xuất PDF/CSV, mở .xls và .xlsm
Trạng thái: chốt (Sprint 8).

## Thiết lập trang
- Kiểu `PageSetup` trong `bubu-model/src/page.rs`: khổ giấy (A4, A3, A5, Letter, Legal), hướng, tỉ lệ (10–400%) hoặc vừa trong N×M trang (0 = tự động), lề tính bằng inch như xlsx (hộp thoại hiện cm), căn giữa, in đường lưới, ngắt trang thủ công, đầu/chân trang (mã Excel `&P`, `&N`...), số trang đầu.
- Engine giữ thiết lập theo sheet id (`bubu-engine/src/print.rs`). Thiết lập trang không phải bước undo, giống Excel. Sửa thì đánh dấu file đã thay đổi.
- Đọc khi mở (`bubu-xlsx/src/page_setup.rs`): `pageSetUpPr fitToPage`, `printOptions`, `pageMargins`, `pageSetup`, `headerFooter`, `rowBreaks`/`colBreaks`. Khi lưu: sheet chưa sửa thì chép nguyên XML gốc như trước (decisions/0008); sheet đã sửa thì ghi lại các phần tử này, giữ các thuộc tính lạ của `<pageSetup>` gốc (`r:id` máy in, số bản...).
- Đầu/chân trang (Sprint 9): mặc định không in số trang. Hộp thoại Thiết lập trang có ô tích "In số trang": tích thì chân trang thành `&CTrang &P / &N` ("Trang 1 / 5" ở giữa), bỏ tích thì xoá chân trang. Ô tích hiện đã tích khi chân trang có `&P`. File có sẵn `<headerFooter>` thì giữ đúng như file. Sheet đã sửa thì ghi lại `<headerFooter>`: giữ nguyên phần tử gốc nếu đầu/chân trang không đổi (để không mất bản trang đầu, trang chẵn), ghi `<headerFooter/>` trống khi không có đầu/chân trang. Trước Sprint 9, sửa đầu/chân trang trong hộp thoại có tác dụng khi in nhưng không được ghi vào file khi lưu. (Lúc đầu Sprint 9 định tự thêm chân trang cho mọi sheet; chủ dự án đổi sang ô tích, mặc định không in.)

## Vùng in và tiêu đề lặp: engine tự quản
- Excel lưu chúng trong tên định nghĩa `_xlnm.Print_Area`, `_xlnm.Print_Titles`. IronCalc giữ tên định nghĩa nhưng tên có nhiều vùng (ví dụ `Sheet1!$A:$B,Sheet1!$1:$2`, lặp cả cột và hàng) bị cắt chỉ còn vùng đầu khi lưu: mất dữ liệu.
- Vì vậy khi mở, engine gỡ hai tên này khỏi model IronCalc và tự giữ (`take_print_names`); khi lưu, `restore.rs` ghi chúng vào `<definedNames>` của workbook.xml. Tên định nghĩa khác vẫn do IronCalc lo (lỗi cắt danh sách vẫn còn với chúng, chưa gặp trong file mẫu).
- Giới hạn: vùng in, tiêu đề lặp và ngắt trang không tự dời khi chèn/xoá hàng cột (Excel có dời).

## PDF: Rust tự vẽ (crate `bubu-export`)
- Chọn tự vẽ bằng krilla 0.8 (`simple-text`) thay vì nhờ WebView in hay LibreOffice: chạy offline, giống nhau trên Mac và Windows, không cần cài thêm gì, và kiểm được bằng test.
- Font: tìm font của ô trong máy bằng fontdb 0.24 (thêm thư mục font của Office trong `/Applications/Microsoft Excel.app` trên Mac, nơi có Calibri). Không có thì thử font thay thế cùng số đo (Carlito, Liberation...), rồi danh sách font thường gặp, chọn font đầu tiên có đủ mọi ký tự của chữ (tiếng Việt). Font được nhúng (cắt bớt chỉ còn ký tự dùng) kèm ToUnicode, nên PDF hiện đúng và chép được chữ trên máy khác. Đo chữ bằng skrifa (krilla đã dùng sẵn).
- Chia trang (`paginate.rs`) như Excel: bỏ hàng/cột ẩn; tỉ lệ cố định thì tôn trọng ngắt trang thủ công; "vừa trong N×M trang" thì bỏ qua ngắt thủ công và giảm tỉ lệ từng 1% tới khi vừa (tối thiểu 10%); tiêu đề lặp in ở mọi trang bắt đầu sau chúng; thứ tự trang: xuống rồi sang ngang. Không có vùng in thì in vùng có giá trị, nền hoặc viền.
- Vẽ ô: nền, thanh dữ liệu và định dạng có điều kiện (qua `cell_look`), đường lưới, viền (nét đơn, đậm, đôi, chấm, gạch), chữ theo căn lề, xuống dòng, chữ tràn sang ô trống bên cạnh, số không vừa thì "####", định dạng kế toán đẩy ký hiệu sang hai mép, màu từ định dạng số, gạch chân/gạch ngang. Ô gộp vẽ một lần trên phần nằm trong trang.
- Kích thước: độ rộng cột theo công thức pixel của Excel (Calibri 11, 96 dpi) đổi sang point, giống lưới trong app.
- Chưa làm: xoay chữ, thụt lề, ảnh và biểu đồ, thang màu/biểu tượng CF, đánh số trang liên tục khi in nhiều sheet, thứ tự trang "sang rồi xuống". Khi máy không có font của ô, chữ dùng font thay thế nên có thể rộng hơn một chút (dễ ra "####" hơn Excel).

## In
- Lệnh In (⌘P / Ctrl+P, nút In, menu Tệp) tạo PDF của sheet đang mở vào thư mục tạm `bubu-excel-print` rồi mở bằng trình xem PDF mặc định, người dùng in từ đó. Thư mục tạm bị xoá khi app thoát và khi app khởi động (phòng lần trước tắt đột ngột). Không gửi gì ra ngoài máy.
- Xuất PDF và In chỉ làm sheet đang mở (như "In sheet đang chọn" của Excel).

## CSV
- Viết tay trong `bubu-export/src/csv.rs` (không thêm thư viện): như "CSV UTF-8 (phân cách bằng dấu phẩy)" của Excel. Có BOM để Excel đọc đúng tiếng Việt, xuống dòng CRLF, chữ đúng như hiển thị (đã áp định dạng số), từ A1 đến ô cuối có giá trị, mọi dòng cùng số cột. Trường có dấu phẩy, ngoặc kép hoặc xuống dòng thì bọc ngoặc kép.
- Bỏ cột bị ẩn (Excel thì giữ): người dùng muốn file CSV giống những gì thấy trên màn hình; cột ẩn thường là cột phụ, xuất ra gây lặp dữ liệu. Hàng bị ẩn vẫn xuất.

## .xls và .xlsm
- .xls (Excel 97-2003): đọc bằng calamine 0.39 (`bubu-xlsx/src/xls.rs`): giá trị, công thức, định dạng ngày (đặt `dd/mm/yyyy`, giờ, ngày giờ), ô gộp, tên sheet. Mất các định dạng khác (màu, viền, độ rộng cột...). Công thức engine không đọc được thì giữ giá trị đã lưu và báo số lượng. Chữ trông như số ("001") được giữ là chữ. Mở xong tính lại ngay, không chạy tính lại nền. Lưu luôn qua "Lưu thành" ra file .xlsx mới, không ghi đè .xls.
- Ngày trong file .xls dùng mốc 1904 (file Mac rất cũ) chưa được chuyển, sẽ lệch 4 năm.
- .xlsm: mở như xlsx; lưu luôn qua "Lưu thành" ra .xlsx, macro bị bỏ (đã có từ sprint trước, sprint này thêm test kiểm gói lưu ra không còn `vbaProject` và không khai báo macro).

## Kiểm tra
- `bubu-cli pdf <file>`: chia trang từng sheet và tạo PDF trong bộ nhớ, chỉ in số trang, hướng, khổ giấy, tỉ lệ, số vùng in, dung lượng và thời gian; không ghi PDF ra đĩa.
- Test tự động dùng file giả: chia trang (`paginate.rs`), PDF sổ cái giả vừa một trang ngang A4 có nhúng font (`bubu-export/tests/pdf.rs`), đọc/ghi thiết lập trang (`bubu-xlsx/tests/print_roundtrip.rs`), .xlsm (`xlsm_to_xlsx.rs`). Test .xls cần LibreOffice để tạo file nên chỉ chạy khi gọi `--ignored` (`xls_open.rs`).
