# Danh sách tính năng - App bảng tính (Excel thay thế) cho kế toán

Dec 2, 2026 · @SeVenT

Tài liệu này liệt kê toàn bộ tính năng cần làm cho app bảng tính tự build, gồm 9 nhóm tính năng, phần kiểm thử và lộ trình. Có export: xlsx, csv và PDF là bắt buộc, các định dạng khác để sau.

## Tổng quan và phạm vi

- **Mục đích:** dùng cá nhân cho sổ sách kế toán, không bán.
- **Nền tảng:** Mac (M1 trở lên, `aarch64`) và Windows, mỗi nền tảng một file cài riêng (.dmg và .exe), build tự động bằng GitHub Actions.
- **Công nghệ dự kiến:** Tauri 2 (khung app), Rust (engine tính toán, đọc/ghi file), IronCalc (engine công thức), calamine và rust\_xlsxwriter (đọc/ghi xlsx), giao diện web với grid vẽ bằng canvas.
- **Mức độ:** làm đến mức Dễ, Vừa và Khó.
- **Cách đọc các bảng bên dưới:** cột Mức là độ khó (Dễ, Vừa, Khó). Cột GĐ là giai đoạn làm (1 = bản dùng được đầu tiên, 2 = tương thích tốt, 3 = hoàn thiện).

## Nhóm 1: Grid, ô và thao tác chỉnh sửa

Grid phải cuộn mượt với hàng triệu ô và thao tác giống Excel để không phải học lại.

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Grid vẽ bằng canvas, cuộn ảo hóa (virtualized), 1 triệu hàng x 16.384 cột | Khó | 1 |
| Nhập liệu vào ô, sửa ô, thanh công thức (formula bar), Enter/Tab/mũi tên di chuyển | Dễ | 1 |
| Chọn ô, chọn vùng, chọn cả hàng/cột, chọn nhiều vùng rời (Ctrl/Cmd) | Vừa | 1 |
| Copy, cut, paste (giữ công thức, dán giá trị, dán định dạng, Paste Special) | Vừa | 1 |
| Copy/paste với Excel và LibreOffice qua clipboard | Vừa | 2 |
| Undo / Redo nhiều bước | Vừa | 1 |
| Fill handle: kéo điền dãy số, ngày, công thức (tự đổi tham chiếu tương đối) | Vừa | 1 |
| Chèn/xóa hàng, cột, ô; ẩn/hiện hàng cột; đổi kích thước, tự giãn (auto-fit) | Vừa | 1 |
| Nhiều sheet: thêm, đổi tên, xóa, kéo sắp xếp, nhân đôi, màu tab | Dễ | 1 |
| Freeze panes (cố định hàng/cột đầu) | Vừa | 1 |
| Tìm kiếm, Tìm và thay thế (trong sheet, cả workbook) | Dễ | 2 |
| Go To (nhảy tới ô/vùng), phím tắt chuẩn (Ctrl+Z/C/V/S, Ctrl+mũi tên...) | Dễ | 1 |
| Ghi chú (comment/note) trên ô | Dễ | 2 |
| Zoom, hiển/ẩn đường lưới, bảo vệ sheet (khóa ô) | Vừa | 3 |
| Chế độ sáng/tối | Dễ | 3 |

## Nhóm 2: Công thức và hàm

Mục tiêu là khoảng 300 hàm phổ biến, ưu tiên nhóm hàm kế toán dùng hàng ngày. IronCalc đã có sẵn khoảng 192 hàm, phần còn lại tự bổ sung.

**Ưu tiên theo file mẫu:** file sổ sách thật hiện dùng 6 hàm là SUM, IF, HLOOKUP, INDEX, MONTH và TODAY, nên 6 hàm này làm đầu tiên trong giai đoạn 1 và phải khớp LibreOffice. Các hàm còn lại trong bảng vẫn được làm theo giai đoạn đã ghi, hàm nào cần thêm từ dữ liệu thật sẽ bổ sung sau.

### Hạ tầng công thức

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Parser công thức, toán tử (+ - \* / ^ & so sánh), độ ưu tiên toán tử | Dễ | 1 |
| Tham chiếu ô: tương đối, tuyệt đối (`$A$1`), hỗn hợp, giữa các sheet, giữa các file | Vừa | 1 |
| Đồ thị phụ thuộc và tính lại chỉ ô bị ảnh hưởng (không tính lại toàn bộ) | Khó | 1 |
| Phát hiện tham chiếu vòng tròn và báo lỗi | Vừa | 1 |
| Mã lỗi chuẩn (#DIV/0!, #N/A, #VALUE!, #REF!, #NAME?, #NUM!) và lan truyền lỗi đúng | Vừa | 1 |
| Ép kiểu ngầm (chuỗi thành số, số thành chuỗi) giống Excel | Khó | 2 |
| Số học chính xác cho tiền tệ: làm tròn kiểu Excel, xử lý sai số dấu phẩy động | Khó | 1 |
| Tên vùng (Named Range), Name Manager | Vừa | 2 |
| Công thức mảng (array formula) và dynamic array tràn ô (spill) | Khó | 3 |
| Nguồn dữ liệu bảng có cấu trúc (structured reference, Table) | Khó | 3 |

### Nhóm hàm

| Nhóm | Hàm tiêu biểu | Mức | GĐ |
| --- | --- | --- | --- |
| Toán và tổng hợp | SUM, SUMIF, SUMIFS, SUMPRODUCT, SUBTOTAL, AGGREGATE, ROUND, ROUNDUP, ROUNDDOWN, MROUND, ABS, MOD, INT, MIN, MAX, AVERAGE, AVERAGEIF(S), COUNT, COUNTA, COUNTIF(S), COUNTBLANK | Dễ | 1 |
| Logic | IF, IFS, AND, OR, NOT, XOR, IFERROR, IFNA, SWITCH | Dễ | 1 |
| Tra cứu | VLOOKUP, HLOOKUP, INDEX, MATCH, XLOOKUP, XMATCH, LOOKUP, CHOOSE, OFFSET, INDIRECT, ROW, COLUMN, ROWS, COLUMNS | Vừa | 1 |
| Văn bản | LEFT, RIGHT, MID, LEN, FIND, SEARCH, SUBSTITUTE, REPLACE, TRIM, UPPER, LOWER, PROPER, TEXT, VALUE, CONCAT, CONCATENATE, TEXTJOIN, TEXTSPLIT, REPT | Dễ | 1 |
| Ngày giờ | TODAY, NOW, DATE, YEAR, MONTH, DAY, EDATE, EOMONTH, DATEDIF, NETWORKDAYS, WORKDAY, WEEKDAY, WEEKNUM | Vừa | 1 |
| Tài chính | PMT, IPMT, PPMT, FV, PV, NPV, IRR, XNPV, XIRR, RATE, NPER, SLN, DB, DDB | Vừa | 2 |
| Thống kê | MEDIAN, MODE, STDEV, VAR, LARGE, SMALL, RANK, PERCENTILE, FREQUENCY | Vừa | 2 |
| Thông tin | ISNUMBER, ISTEXT, ISBLANK, ISERROR, ISNA, ISFORMULA, TYPE | Dễ | 2 |
| Mảng động | FILTER, SORT, SORTBY, UNIQUE, SEQUENCE, TAKE, DROP, CHOOSECOLS, HSTACK, VSTACK, TOCOL | Khó | 3 |
| Hàm nâng cao | LET, LAMBDA, MAP, REDUCE, BYROW | Khó | 3 |

## Nhóm 3: Định dạng ô, số, tiền tệ và ngày

Phần này quyết định sổ sách nhìn có đúng chuẩn kế toán Việt Nam hay không, nên số, tiền và ngày được làm kỹ ngay từ giai đoạn 1.

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Font, cỡ chữ, đậm/nghiêng/gạch chân, màu chữ, màu nền | Dễ | 1 |
| Căn lề ngang/dọc, xuống dòng trong ô (wrap text), thụt lề, xoay chữ | Vừa | 1 |
| Viền ô (kiểu, màu, độ dày), gộp ô (merge), canh giữa nhiều cột | Vừa | 1 |
| Định dạng số: số thập phân, dấu phân cách hàng nghìn, phần trăm | Dễ | 1 |
| Định dạng tiền tệ và kế toán (VND, USD), số âm trong ngoặc hoặc màu đỏ | Vừa | 1 |
| Định dạng ngày giờ dd/mm/yyyy, tháng/năm, thứ | Vừa | 1 |
| Định dạng tuỳ chỉnh (custom number format) như `#,##0;(#,##0);-` | Khó | 2 |
| Dấu phân cách theo vùng: dấu chấm hàng nghìn và dấu phẩy thập phân kiểu Việt Nam | Vừa | 1 |
| Định dạng khoa học, phân số, văn bản (text), mã bưu chính | Dễ | 3 |
| Sao chép định dạng (Format Painter), xoá định dạng | Dễ | 2 |
| Định dạng có điều kiện: tô màu theo giá trị, tô hàng trùng, top/bottom, thanh dữ liệu đơn giản | Khó | 2 |
| Kiểu ô (cell styles) và theme màu | Vừa | 3 |
| Hiển thị `####` khi ô quá hẹp, tự co chữ (shrink to fit) | Dễ | 2 |

## Nhóm 4: Quản lý dữ liệu

Nhóm này cùng SUMIFS và các hàm mảng động giúp tổng hợp số liệu.

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Sắp xếp (sort) theo 1 và nhiều cột, tăng/giảm, theo màu | Vừa | 1 |
| Bộ lọc (AutoFilter): theo giá trị, điều kiện số/ngày/văn bản, tìm trong danh sách lọc | Vừa | 1 |
| Data validation: danh sách thả xuống, giới hạn số/ngày/độ dài, thông báo lỗi | Vừa | 2 |
| Xóa dữ liệu trùng lặp | Dễ | 2 |
| Tách cột (Text to Columns) | Vừa | 3 |
| Tổng phụ (Subtotal) và nhóm hàng (Group/Outline) thu gọn | Khó | 3 |
| Chủ đề bảng (Table) có dòng tiêu đề, dòng tổng, tự mở rộng | Khó | 3 |
| Tìm giá trị (Goal Seek) đơn giản | Vừa | 3 |
| Liên kết dữ liệu giữa các file (external link) và cập nhật | Khó | 3 |

## Nhóm 5: Mở, lưu, import và export file

App có export: xlsx, csv và PDF làm ngay ở giai đoạn 1 và 2, các định dạng còn lại làm sau.

### Mở và lưu (định dạng chính)

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Mở file .xlsx (công thức, giá trị, định dạng, nhiều sheet, merge, freeze, validation) | Khó | 1 |
| Lưu file .xlsx mở lại được trong Excel và LibreOffice không lỗi, không mất định dạng | Khó | 1 |
| Mở file .xlsm (bỏ macro, giữ phần dữ liệu) và cảnh báo khi lưu sẽ mất macro | Vừa | 2 |
| Mở file .xls cũ (chỉ đọc hoặc lưu sang .xlsx) | Vừa | 2 |
| Ghi nhớ file gần đây, mở bằng cách kéo thả và double-click file .xlsx | Dễ | 1 |
| Tự lưu khôi phục (autosave) và sao lưu trước khi ghi đè | Vừa | 1 |
| File có mật khẩu: mở và đặt mật khẩu | Vừa | 3 |

### Import

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Import CSV/TSV (chọn dấu phân cách, mã hóa UTF-8, kiểu cột) | Dễ | 1 |
| Import .ods (LibreOffice) | Dễ | 3 |
| Paste từ web/phần mềm khác dạng bảng | Vừa | 2 |

### Export

| Định dạng | Ghi chú | Mức | GĐ |
| --- | --- | --- | --- |
| .xlsx | "Save As" bản sao, xuất từng sheet hoặc cả workbook | Khó | 1 |
| .csv / .tsv | Xuất sheet đang mở, chọn dấu phân cách và mã hóa (có BOM cho Excel dùng tiếng Việt) | Dễ | 1 |
| .pdf | Xuất sheet, vùng chọn hoặc cả workbook, theo cấu hình in | Vừa | 2 |
| .ods | Cho người dùng LibreOffice | Vừa | 3 |
| .json | Xuất dữ liệu thô nếu cần xử lý bằng chương trình | Dễ | 3 |
| .html | Xuất bảng để dán vào email | Dễ | 3 |

Lưu ý: khi lưu xlsx, phần không hỗ trợ (chart, pivot, macro) có thể bị mất, nên app sẽ cảnh báo trước khi lưu đè và đề nghị lưu bản sao.

## Nhóm 6: In ấn và xuất PDF

Sổ sách kế toán thường phải in ra giấy A4, nên nhóm này cần làm cẩn thận.

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Xem trước khi in (Print Preview), chọn máy in | Vừa | 2 |
| Khổ giấy (A4, A3, Letter), hướng giấy dọc/ngang, lề trang | Dễ | 2 |
| Vùng in (Print Area), ép vừa 1 trang rộng (fit to width), tỉ lệ in | Vừa | 2 |
| Ngắt trang thủ công và tự động, hiển thị đường ngắt trang | Khó | 2 |
| Lặp lại hàng tiêu đề ở mỗi trang (Print Titles) | Vừa | 2 |
| Header/footer: số trang, tên file, ngày in | Vừa | 2 |
| In có/không có đường lưới | Dễ | 3 |
| Xuất PDF (giống hệt bản in, nhúng font Việt đúng dấu) | Vừa | 2 |

## Nhóm 7: Cài đặt, hiệu năng và an toàn dữ liệu

Phần này đảm bảo app cài được bằng một cú click trên cả hai hệ điều hành và không làm mất sổ sách.

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| File cài Mac (.dmg, chạy trên chip Apple M1 trở lên) | Vừa | 1 |
| File cài Windows (.exe, NSIS) | Vừa | 1 |
| Tự động build cả hai bản bằng GitHub Actions mỗi khi có bản mới | Vừa | 1 |
| Không ký số (dùng cá nhân): hướng dẫn mở lần đầu trên Mac (chuột phải, Open) và Windows (More info, Run anyway) | Dễ | 1 |
| Chạy hoàn toàn offline, dữ liệu chỉ nằm trên máy, không gửi đi đâu | Dễ | 1 |
| Mở file bằng double-click (gắn liên kết .xlsx với app) | Vừa | 2 |
| Hiệu năng: mở file 100.000 dòng dưới vài giây, gõ công thức không giật | Khó | 2 |
| Tự lưu khôi phục khi app tắt đột ngột, sao lưu bản cũ theo thời gian | Vừa | 1 |
| Báo lỗi khi file hỏng, không ghi đè file gốc khi ghi lỗi | Vừa | 1 |
| Ngôn ngữ giao diện tiếng Việt và tiếng Anh | Dễ | 3 |
| Tự cập nhật phiên bản mới trong app | Vừa | 3 |

## Nhóm 8: Hỗ trợ tiếng Việt

Tiếng Việt là yêu cầu bắt buộc từ giai đoạn 1, vì sổ sách và tên sheet dùng nhiều chữ có dấu.

| Tính năng | Mức | GĐ |
| --- | --- | --- |
| Gõ Telex/VNI vào ô đúng, không mất dấu hay nhảy chữ (dùng ô nhập thật ẩn thay vì tự bắt phím trên canvas) | Khó | 1 |
| Font mặc định hiển thị đủ dấu trên Mac và Windows, không chồng dấu | Vừa | 1 |
| Tên sheet có dấu và khoảng trắng dùng được trong công thức, ví dụ `'VÍ TRẢ SAU MOMO'!A1`, và đổi tên sheet thì công thức tự cập nhật | Vừa | 1 |
| HLOOKUP, VLOOKUP, MATCH khớp đúng chuỗi tiếng Việt có dấu (chuẩn hóa Unicode: dạng dựng sẵn và dạng tổ hợp coi như nhau) | Vừa | 1 |
| Sắp xếp theo thứ tự bảng chữ cái tiếng Việt (a, ă, â, b, c...) | Vừa | 2 |
| Tìm kiếm tùy chọn không phân biệt dấu (tìm "nguyen" ra "Nguyên") | Vừa | 2 |
| UPPER, LOWER, PROPER, LEN, LEFT, MID, SEARCH chạy đúng với chữ có dấu | Vừa | 1 |
| Định dạng số, tiền và ngày kiểu Việt Nam, tên tháng "Tháng 10" | Vừa | 1 |
| Xuất CSV UTF-8 có BOM để Excel mở không lỗi chữ; PDF nhúng font | Vừa | 2 |
| Giao diện app bằng tiếng Việt | Dễ | 1 |

## Bổ sung từ file mẫu thực tế

Tám điểm sau rút ra từ file sổ sách mẫu (11 sheet) mà danh sách ở trên chưa ghi rõ.

| Tính năng | Vì sao cần | Mức | GĐ |
| --- | --- | --- | --- |
| Hiện/ẩn sheet, giữ trạng thái ẩn khi lưu | File có 1 sheet bị ẩn | Dễ | 1 |
| Định dạng số kế toán đúng kiểu Excel: số 0 hiện thành dấu "-", số canh đều hai bên, số âm có dấu trừ | Dùng ở hơn 100 ô | Vừa | 1 |
| Tham chiếu dải mở rộng như `SUM(B5:B1000)` cộng cả ô trống, chạy nhanh | Dùng ở nhiều cột | Dễ | 1 |
| Công thức chứa hằng số và phép tính trực tiếp như `=100*25900` | Dùng ở sheet nợ | Dễ | 1 |
| Tham chiếu ô cùng sheet nối số tháng trước sang tháng sau, phát hiện vòng tròn đúng | Dùng ở sheet thẻ tín dụng | Vừa | 1 |
| Công thức theo ngày hôm nay (`MONTH(TODAY())`): kết quả đổi theo ngày mở file | Dùng ở 5 sheet | Dễ | 1 |
| HLOOKUP khớp chính xác tiêu đề tháng tiếng Việt, ví dụ "Tháng 11" | Dùng ở sheet tổng hợp nợ | Vừa | 1 |
| Giữ nguyên độ rộng cột, tô màu nền, in đậm khi mở rồi lưu lại | Đã chỉnh sẵn ở mọi sheet | Vừa | 1 |

## Bổ sung từ file mẫu thứ 2 (sổ công nợ nhà cung cấp)

File này có 13 sheet, khoảng 56.700 ô và 12.700 công thức; phần lớn là VLOOKUP nối bảng tổng hợp với các sheet tháng. Mười lăm điểm dưới đây chưa được ghi rõ ở trên.

| Tính năng | Vì sao cần | Mức | GĐ |
| --- | --- | --- | --- |
| Tham chiếu cả cột (`A:A`) và dải mở đến hàng cuối (`D7:D1048576`), chỉ quét vùng có dữ liệu | COUNTIF trên cả cột dùng 1.193 lần, quét 1 triệu hàng sẽ treo app | Khó | 1 |
| Hiệu năng VLOOKUP: lập chỉ mục tra cứu hoặc bộ nhớ đệm | Khoảng 6.800 VLOOKUP trên vùng `B6:G6000` của 10 sheet | Khó | 1 |
| Tên sheet giống địa chỉ ô như `T1`, `T2` phải bọc nháy đơn (`'T1'!B6`) | Parser công thức phân biệt được sheet và ô | Vừa | 1 |
| Tiền tố `_xlfn.` trong file (ví dụ `_xlfn.IFNA`): đọc thành hàm thật, lưu lại đúng tiền tố | Để Excel mở file đã lưu không lỗi | Vừa | 1 |
| Giữ kiểu text cho mã số thuế có số 0 đầu (`0100235654`), không tự đổi thành số | Mất số 0 đầu sẽ hỏng VLOOKUP | Dễ | 1 |
| Định dạng số âm trong ngoặc `#,##0_);\(#,##0\)` và kiểu `[Red]` hiện số âm màu đỏ | Dùng ở 28.700 ô | Vừa | 1 |
| Định dạng có ký hiệu đồng `_-* #,##0\ _₫_-` | Hiển thị đúng ₫ | Vừa | 1 |
| Conditional formatting tô giá trị trùng (duplicate values) | File dùng 2 quy tắc ở cột Mã NCC và Tên NCC | Khó | 2 |
| Ô gộp (19 ô) và tiêu đề nhiều dòng trong một ô | Tiêu đề bảng tổng hợp | Vừa | 1 |
| Cột ẩn, bộ lọc có sẵn, freeze panes: giữ nguyên khi mở rồi lưu | File có cột ẩn AL:AN và bộ lọc A6:AO330 | Vừa | 1 |
| Nối bảng bằng công thức (VLOOKUP/INDEX-MATCH/XLOOKUP giữa các sheet) | Cách file tổng hợp số liệu từng tháng | Vừa | 1 |
| Cảnh báo khoá không khớp: bôi màu dòng mà VLOOKUP không tìm thấy khoá và đếm số dòng lệch ở thanh trạng thái | `IFNA(...,0)` biến lỗi thành 0 nên số sai không báo | Vừa | 2 |
| Hàm SUMIF, COUNTIF, IFNA, ROW chạy đúng với tham chiếu giữa sheet | File dùng 18 SUMIF, 1.193 COUNTIF, 336 ROW | Dễ | 1 |
| Sheet nhiều dòng (khoảng 450 dòng mỗi sheet tháng) cuộn và lọc mượt | File có 13 sheet | Vừa | 1 |
| Tên sheet có dấu và khoảng trắng như `'Tổng hợp CN phải trả'` | Đã có ở nhóm tiếng Việt, nhắc lại để test | Dễ | 1 |

## Nhóm 9: Thông báo và hộp thoại lỗi

Mã lỗi hiển thị trong ô (`#N/A`, `#REF!`, `#NAME?`, `#VALUE!`, `#DIV/0!`, `#NUM!`) dùng đúng như Excel, không làm gì thêm. Bảng dưới chỉ liệt kê các tình huống app phải hiện thông báo hoặc hộp thoại, viết bằng tiếng Việt.

| Tình huống | Thông báo | Nút | Mức | GĐ |
| --- | --- | --- | --- | --- |
| Công thức sai cú pháp (thiếu ngoặc, sai dấu) | Nêu rõ lỗi và vị trí, không cho lưu công thức hỏng | Sửa lại, Huỷ | Dễ | 1 |
| Tham chiếu vòng tròn | Báo ô tham chiếu chính nó và kết quả có thể sai | Đồng ý, Xem ô liên quan | Vừa | 1 |
| Gõ tên sheet không tồn tại | Báo "Không tìm thấy sheet" và không mở hộp chọn file như Excel | Đồng ý | Dễ | 1 |
| Xoá sheet đang được công thức khác dùng | Báo số công thức bị ảnh hưởng và sẽ thành `#REF!` | Xoá, Huỷ | Vừa | 2 |
| Không mở được file (hỏng hoặc không phải xlsx hợp lệ) | Nói rõ file gốc không bị thay đổi | Mở bản chỉ đọc, Đóng | Vừa | 1 |
| Không lưu được (file đang mở nơi khác, không có quyền ghi) | Gợi ý lưu bản sao ở nơi khác | Lưu bản sao, Huỷ | Dễ | 1 |
| Đóng file hoặc thoát app khi chưa lưu | Hỏi có lưu thay đổi không | Lưu, Không lưu, Huỷ | Dễ | 1 |
| Lưu trùng tên file đã có | Hỏi có ghi đè không | Ghi đè, Đổi tên, Huỷ | Dễ | 1 |
| App tắt đột ngột, còn bản tự lưu | Hỏi có khôi phục không | Khôi phục, Bỏ | Vừa | 1 |
| File có phần app không hỗ trợ (chart, pivot, macro) sẽ mất khi lưu | Cảnh báo và gợi ý lưu bản sao để giữ file gốc | Lưu bản sao, Vẫn lưu, Huỷ | Vừa | 2 |
| Tính lại công thức lâu (nhiều VLOOKUP) | Hiện tiến trình "Đang tính lại" | Huỷ | Vừa | 2 |
| Không ghi được file khi xuất CSV/PDF | Báo thư mục không có quyền ghi | Đồng ý, Chọn nơi khác | Dễ | 2 |

## Kiểm thử và đối chiếu kết quả

Với sổ sách, sai một số là hỏng cả báo cáo, nên kiểm thử là một hạng mục làm song song, không phải bước cuối.

| Hạng mục | Mô tả | GĐ |
| --- | --- | --- |
| Test từng hàm | Mỗi hàm có nhiều ca test, gồm ca biên: ô trống, chuỗi thay vì số, số âm, lỗi lan truyền | 1 |
| Đối chiếu với LibreOffice | Mở file mẫu bằng app mới và LibreOffice, so kết quả từng ô, báo các ô lệch | 1 |
| Test làm tròn và tiền tệ | Kiểm tra ROUND, cộng nhiều số lẻ, sai số dấu phẩy động với dữ liệu VND lớn | 1 |
| Test vòng đọc ghi file | Mở rồi lưu lại file mẫu, so với file gốc: công thức, định dạng, merge, độ rộng cột | 1 |
| File mẫu thật của bạn | 5 đến 10 file sổ sách thật (đã xoá số nhạy cảm) dùng làm bộ test hồi quy | 1 |
| Chạy test tự động | Mỗi lần sửa code, GitHub Actions chạy toàn bộ test trên Mac và Windows | 2 |
| Cảnh báo độ tin cậy | Thời gian đầu vẫn giữ Excel/LibreOffice để đối chiếu trước khi nộp báo cáo thật | 2 |
| File mẫu 11 sheet | File sổ sách cá nhân đã gửi làm bộ test đầu tiên: mở, so từng ô công thức với LibreOffice, lưu lại và mở lại, kiểm tra chữ có dấu và sheet ẩn | 1 |

## Lộ trình

Công việc chia thành ba giai đoạn; mỗi giai đoạn kết thúc khi pass bộ test của nó.

1. **Giai đoạn 1, bản dùng được:** grid, nhập liệu, hàm cơ bản, định dạng số và tiền Việt Nam, sort/filter, mở và lưu xlsx, export xlsx và csv, file cài Mac và Windows. Cổng nghiệm thu: mở được file sổ sách mẫu, kết quả khớp LibreOffice, lưu lại mở được trong Excel.
2. **Giai đoạn 2, tương thích tốt:** hàm tài chính và thống kê, custom number format, conditional formatting, data validation, find/replace, in ấn và xuất PDF, hiệu năng với file lớn. Cổng nghiệm thu: in được sổ chuẩn A4 và test tự động chạy trên cả hai nền tảng.
3. **Giai đoạn 3, hoàn thiện:** dynamic array, LET/LAMBDA, Table, group/outline, external link, mật khẩu file, đa ngôn ngữ, tự cập nhật.
