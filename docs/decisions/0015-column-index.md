# 0015: Chỉ mục theo cột cho VLOOKUP, MATCH, COUNTIF, SUMIF
Trạng thái: chốt (Sprint 6).

## Vì sao
File sổ sách thường có hàng nghìn `VLOOKUP(mã, DanhMuc!$A:$C, 2, 0)` và `COUNTIF($B:$B, B2)`. IronCalc cho mỗi công thức quét lại cả cột, nên thời gian tăng theo số hàng nhân số công thức:
- VLOOKUP/MATCH tìm chính xác trên cả cột (`$A:$C`) mà không thấy thì đọc đủ 1.048.576 hàng. MATCH còn chép cả cột ra một danh sách mỗi lần gọi.
- COUNTIF/SUMIF đọc mọi ô của vùng điều kiện cho mỗi công thức.
- Mỗi lần đọc cả cột, `Worksheet::dimension()` (tìm hàng/cột cuối có dữ liệu) lại duyệt toàn bộ ô của sheet.

File giả 5.000 dòng sổ (28.000 công thức) mất 12,8 giây để tính lại toàn bộ.

## Làm gì
Patch `vendor/patches/0006-column-index-for-lookups-and-criteria.patch` (file mới `src/functions/column_index.rs`):
- **Chỉ mục cột**: công thức đầu tiên cần một cột (từ 64 hàng trở lên) sẽ tính cột đó một lần và xếp mọi giá trị theo kiểu: chữ (viết thường), số, chữ đọc được như số. Các công thức sau trong cùng lượt tính lấy danh sách hàng *có thể* khớp từ chỉ mục.
- **Vẫn kiểm bằng điều kiện cũ**: mỗi hàng ứng viên vẫn được kiểm lại bằng đúng hàm so sánh của IronCalc. Chỉ mục chỉ dùng để bỏ qua những hàng chắc chắn không khớp.
- Chỉ dùng chỉ mục cho phép so bằng đơn giản: chữ không có `* ? ~`, hoặc số có độ lớn từ 1 trở lên. Những trường hợp còn lại vẫn quét như cũ: số nhỏ hơn 1 (như 0,3 hay 0,1+0,2), ký tự đại diện, ngày, TRUE/FALSE, mã lỗi, `<>`, `>`, `<`, chuỗi rỗng.
- VLOOKUP/MATCH tìm chính xác chỉ đọc phần cột có dữ liệu; dưới đó là ô trống.
- Vùng có dữ liệu của mỗi sheet được đo một lần cho mỗi lượt tính.
- `bubu-engine/src/deps.rs`: các công thức đọc cùng một vùng của một cột được gom thành một nhóm. Mỗi nhóm được kiểm một lần cho mỗi lần sửa, thay vì một lần cho mỗi ô bị ảnh hưởng.

## Vì sao không sai số liệu
- Chỉ mục và vùng dữ liệu chỉ tồn tại **trong một lượt tính**. Chúng bị xoá khi lượt tính bắt đầu và khi kết thúc. Người dùng sửa ô luôn ở giữa hai lượt tính.
- Trong một lượt tính, không có ô nào được thêm hay xoá: công thức chỉ ghi giá trị vào chính ô của nó. Ngoại lệ duy nhất là mảng động (FILTER, SEQUENCE… tràn sang ô khác). Khi workbook có mảng động, cả chỉ mục lẫn bộ nhớ vùng dữ liệu đều tắt.
- Nếu một ô trong cột đang được tính dở (công thức đọc vùng chứa chính nó), chỉ mục không được dựng và hàm quét như cũ.
- Nếu lượt tính bị bỏ dở hoặc đệ quy quá sâu trong lúc dựng chỉ mục, chỉ mục bị bỏ.
- `Model::set_column_index_enabled(false)` tắt toàn bộ patch này và quay về cách quét gốc của IronCalc.

## Kiểm chứng
- `crates/bubu-engine/src/tests_index.rs`: 300 hàng dữ liệu giả trộn chữ hoa/thường, chữ có dấu, số, "12" dạng chữ, 0,1+0,2, 1−2⁻⁵³, TRUE, #DIV/0!, "", ô trống. 264 công thức VLOOKUP, HLOOKUP, MATCH, INDEX/MATCH, COUNTIF, COUNTIFS, SUMIF, SUMIFS, AVERAGEIF với 22 kiểu giá trị tìm. So từng ô giữa bật và tắt patch, cả khi tính lại toàn bộ lẫn khi sửa ô: 0 ô lệch. Cố tình làm hỏng chỉ mục thì test báo 38 ô lệch.
- 2 file mẫu thật: 0 ô lệch so với giá trị Excel lưu sẵn, so với tính lại toàn bộ và so với LibreOffice (trừ 4 ô LibreOffice tính khác Excel, đã biết từ 0002).
- Bộ test của IronCalc: mọi test đạt, trừ `a_whole_column_read_records_one_rectangle`, test này đã lỗi từ patch 0001.

## Kết quả
Xem docs/perf.md.

## Còn để sau
- XLOOKUP, HLOOKUP và MATCH theo hàng ngang vẫn quét như cũ (XLOOKUP đã chỉ đọc phần có dữ liệu).
- COUNTIF/SUMIF với điều kiện `>`, `<`, ký tự đại diện, hoặc số nhỏ hơn 1 vẫn quét toàn bộ vùng.
