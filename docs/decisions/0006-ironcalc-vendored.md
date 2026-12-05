# 0006: Chép ironcalc_base vào vendor/ và sửa để tính lại tăng dần
Trạng thái: chốt (Sprint 2).

## Vì sao
IronCalc 0.9.1 chỉ có `Model::evaluate()` tính lại toàn bộ. Hàm tính một ô (`evaluate_cell`) là `pub(crate)`.
File công nợ (12.718 công thức) mất khoảng 6,6 giây cho mỗi lần tính, nên không thể tính lại sau mỗi lần sửa ô.
Khi đo bằng `sample`, khoảng 75% thời gian nằm ở `Evaluation::record_seen`. Hàm này ghi lại mọi ô đã đọc để theo dõi vùng tràn của mảng động.
Workbook không có mảng động thì không cần ghi những thông tin đó.

## Làm gì
- `vendor/ironcalc_base/`: bản 0.9.1 tải từ crates.io (sha256 ecf55ea346dcda5e0f0034d8300dc2d40ffbcb64e7c4db23bfa1d8a0cf11c738), cộng các bản sửa trong `vendor/patches/`.
- Cargo.toml gốc có `[patch.crates-io] ironcalc_base = { path = "vendor/ironcalc_base" }`. Crate `ironcalc` (đọc ghi xlsx) vẫn lấy từ crates.io.
- `vendor/patches/0001-evaluate-cells-skip-seen.patch` (chỉ sửa `src/evaluation.rs`):
  - Không ghi `seen` khi workbook không có mảng động (cờ `track_seen`).
  - Thêm `Model::evaluate_cells(dirty)`. Hàm này đánh dấu mọi ô công thức ngoài `dirty` là đã tính, rồi chỉ tính các ô trong `dirty`; ô nào trong `dirty` đọc ô khác trong `dirty` thì IronCalc tự đệ quy.
  - Nếu có mảng động, hoặc lượt tính phải làm lại, hàm quay về `evaluate()` và trả false.
- `vendor/patches/0002-custom-num-fmt-ids-from-164.patch` (chỉ sửa `src/number_format.rs`, Sprint 3): định dạng số mới nhận mã từ 164 trở lên. Bản gốc cấp từ 50, mà Excel để dành mã dưới 164 cho định dạng có sẵn (50–81 là định dạng theo vùng Đông Á), nên Excel có thể hiển thị sai.
- `vendor/patches/0003-user-model-history-clipboard-tags.patch` (Sprint 4): nhóm bước undo, giới hạn lịch sử, copy/paste theo vùng, xoá hàng/sheet trả lại công thức khi undo, nhãn trong bước undo, style cả hàng/cột. Chi tiết ở decisions/0009. Sinh bằng `git diff --relative=vendor/ironcalc_base` nên đường dẫn dạng `a/src/...`.
- `vendor/patches/0004-exact-lookup-without-regex.patch` (Sprint 4): VLOOKUP/HLOOKUP/MATCH tìm chính xác. Chuỗi không có ký tự đại diện (`* ? ~`) thì so không phân biệt hoa thường mà không dựng regex, không chép chữ thường từng ô; VLOOKUP/HLOOKUP chỉ đọc cột (hàng) tìm kiếm đến ô khớp đầu tiên. Trên file công nợ, tính lại toàn bộ bản dev giảm từ khoảng 2,9 giây còn 0,6 giây, bản release từ 1,3 còn 0,5 giây; kết quả so với giá trị Excel lưu không đổi.
- `vendor/patches/0005-parse-formula-without-writing.patch` (Sprint 5): `Model::parse_formula` phân tích công thức mà không ghi vào ô, để kiểm lỗi cú pháp và sheet không tồn tại trước khi ghi (xem decisions/0013).
- `vendor/patches/0006-column-index-for-lookups-and-criteria.patch` (Sprint 6): chỉ mục theo cột dùng trong một lượt tính cho VLOOKUP/MATCH tìm chính xác và COUNTIF(S)/SUMIF(S)/AVERAGEIF(S) so bằng; VLOOKUP/MATCH chỉ đọc phần cột có dữ liệu; đo vùng dữ liệu của sheet một lần mỗi lượt. Chi tiết ở decisions/0015.
- `vendor/patches/0007-excel-results-for-stdeva-convert-valuetotext.patch` (Sprint 6): sửa 3 chỗ IronCalc tính khác Excel, tìm ra khi so bảng test hàm (bubu-functions) với LibreOffice: STDEVA/STDEVPA/VARA/VARPA tính TRUE/FALSE và chữ dạng số gõ thẳng làm đối số (chữ khác số thì #VALUE!); CONVERT độ C dùng 273,15 thay vì 273,5; VALUETOTEXT nhận tham số định dạng 0/1 (1 thì chữ được bọc ngoặc kép). Test `fn_convert` của IronCalc vốn mong đợi kết quả sai (68 °F = 19,65 °C) nên sửa thành 20 như Excel.
- `vendor/patches/0008-whole-column-test-with-dynamic-array.patch` (Sprint 6): test `a_whole_column_read_records_one_rectangle` của IronCalc thêm một ô SEQUENCE. Từ patch 0001, việc ghi lại vùng đã đọc chỉ bật khi workbook có mảng động, nên test cũ (không có mảng động) không còn gì để kiểm và báo lỗi. Code không đổi.
- `vendor/patches/0009-lookup-misses-and-cf-used-area.patch` (Sprint 7): ghi lại công thức tra cứu chính xác không tìm thấy khoá (file mới `src/functions/lookup_misses.rs`); tính CF chỉ trong vùng có dữ liệu. Chi tiết ở decisions/0017.
- `vendor/patches/0010-formula-evaluation-for-data-validation.patch` (Sprint 7): file mới `src/bubu_validation.rs`, tính giá trị gõ vào và công thức tại một ô mà không ghi, dùng cho kiểm tra dữ liệu (decisions/0017).
- `vendor/patches/0011-empty-key-and-empty-cells-in-exact-lookups.patch` (Sprint 7): VLOOKUP/HLOOKUP tìm chính xác với khoá rỗng trả #N/A, ô trống không còn khớp khoá 0 hay khoá rỗng, như Excel và LibreOffice; khoá rỗng tính là không khớp khoá. Chi tiết ở decisions/0017.
- `vendor/patches/0012-all-border-styles-with-excel-names.patch` (Sprint 9, chỉ sửa `src/types.rs`): `BorderStyle` thêm `Hair`, `Dashed`, `DashDot`, `DashDotDot` (thêm ở cuối để mã bitcode các kiểu cũ không đổi), và ghi tên theo chuẩn xlsx (`mediumDashed`, `slantDashDot`...). Bản gốc ghi chữ thường (`mediumdashed`), sai schema. Phần đọc nằm trong crate `ironcalc` (không vendor) vẫn đọc các tên này thành nét mảnh, nên `bubu-xlsx/src/border_styles.rs` đọc lại kiểu viền từ `styles.xml` ngay sau khi mở và ghi đè vào model.
- `crates/bubu-engine/src/deps.rs`: đồ thị phụ thuộc dựng từ `parsed_formulas`. Ô có OFFSET, INDIRECT, TODAY, NOW, RAND, CELL, INFO, tên định nghĩa, bảng, vùng ghép `A1:INDEX(...)` thì luôn tính lại. Khi công thức thêm, đổi hay mất thì đồ thị dựng lại khi cần (khoảng 3 ms cho file công nợ).

## Kết quả (bản release, M1)
| | File 1 | File công nợ |
| --- | --- | --- |
| Tính lại toàn bộ | 2 ms -> 1 ms | 6,6 giây -> khoảng 1,2 giây |
| Sửa một ô số rồi tính lại (`bubu-cli recalc`, 20 lần) | 0,2 ms | trung vị 0,8 ms, lâu nhất 81 ms (870 ô phụ thuộc) |
| Lệch so với tính lại toàn bộ | 0 | 0 |

Test trong `crates/bubu-engine/src/tests_recalc.rs` so tính lại một phần với tính lại toàn bộ, gồm 60 lượt sửa ngẫu nhiên.

## Cập nhật IronCalc
1. `scripts/update-ironcalc.sh <phiên bản>`: tải crate, in sha256, áp lại các patch. Nếu patch không áp được thì sửa tay rồi sinh lại file patch (`diff -u` với bản gốc).
2. Đổi `ironcalc = "<phiên bản>"` trong Cargo.toml.
3. Chạy `cargo test --workspace`, `bubu-cli recalc` và `bubu-cli compare` trên 2 file mẫu.

Bộ test riêng của ironcalc_base (chạy trong bản chép ra ngoài workspace, `cargo test --lib`): mọi test đạt (Sprint 7, 2765 test). `test_to_from_bytes::errors` trước đây lỗi cả ở bản gốc, nay đã đạt.

Có thể gửi bản sửa lên IronCalc (PR công khai) để khỏi phải giữ patch. Việc này chỉ làm khi chủ dự án đồng ý.

## Chỗ IronCalc khác Excel (để sprint sau)
- `SUMIF(vùng, điều kiện, ô_đầu)`: Excel tự nới vùng tính theo kích thước vùng điều kiện, còn IronCalc trả #VALUE!. Đồ thị phụ thuộc đã tính theo vùng nới.
- Tham chiếu vòng tròn: IronCalc cho #CIRC!. Excel hiện 0 kèm cảnh báo; LibreOffice cho Err:522.
