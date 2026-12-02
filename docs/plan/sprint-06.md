# Sprint 6: Mở rộng hàm và hiệu năng

Mục tiêu: phủ các hàm kế toán hay dùng và mở file công nợ nhanh.

## Việc cần làm
- Thêm hàm theo nhóm trong bubu-functions: toán (SUMPRODUCT, ABS, ROUNDUP, ROUNDDOWN, MOD), văn bản (LEFT, RIGHT, MID, TRIM, CONCAT, TEXT, SUBSTITUTE), ngày (DATE, EOMONTH, DATEDIF, YEAR), logic (AND, OR, IFS, SWITCH), tra cứu (XLOOKUP, MATCH).
- Đặt chỉ mục cho VLOOKUP và COUNTIF trên cột lớn để 6.800 VLOOKUP và 1.200 COUNTIF cả cột chạy nhanh.
- Tính lại tăng dần và chạy nền, giao diện không đứng khi tính. Ghi số liệu vào docs/perf.md.
- Mỗi hàm có test so với LibreOffice.

## Hoàn thành khi
khoảng 300 hàm có test; file công nợ mở và tính lại dưới 3 giây.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
