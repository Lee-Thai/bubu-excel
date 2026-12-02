# Sprint 2: Công thức cơ bản và mở xlsx

Mục tiêu: mở được 2 file mẫu và tính đúng các hàm chính.

## Việc cần làm
- Tích hợp IronCalc trong bubu-engine: tham chiếu tương đối, tuyệt đối, giữa sheet (tên có dấu, khoảng trắng, 'T1'), cả cột A:A và dải mở D7:D1048576 chỉ quét vùng có dữ liệu.
- Hàm: SUM, IF, HLOOKUP, INDEX, MONTH, TODAY, VLOOKUP, SUMIF(S), COUNTIF(S), IFNA, IFERROR, ROW, ROUND.
- Mã lỗi chuẩn Excel; phát hiện tham chiếu vòng tròn; đồ thị phụ thuộc, tính lại chỉ ô bị ảnh hưởng.
- Mở xlsx: giá trị, công thức, nhiều sheet, sheet ẩn, mã số thuế dạng text có số 0 đầu, tiền tố _xlfn.
- Chạy bubu-cli compare trên 2 file mẫu và sửa đến khi hết lệch.

## Hoàn thành khi
2 file mẫu mở được; kết quả các hàm chính ở file sổ tài chính cá nhân khớp LibreOffice 100% từng ô; file công nợ mở dưới 5 giây và không treo.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
