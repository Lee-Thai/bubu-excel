# 0011: Sắp xếp và AutoFilter
Trạng thái: chốt (Sprint 4).

## Thứ tự tiếng Việt (bubu-vi)
- Chữ cái: a ă â b c d đ e ê (f) g h i (j) k l m n o ô ơ p q r s t u ư v (w) x y (z).
- So từng chữ cái trước, chỉ khi giống hết mới so dấu thanh theo thứ tự từ điển: không dấu, huyền, hỏi, ngã, sắc, nặng. Ví dụ "mà" < "mac".
- Không phân biệt hoa thường, bỏ khoảng trắng đầu cuối. Chữ gõ dạng tổ hợp (dấu rời) xếp như chữ dựng sẵn.
- Không cần thư viện ngoài (bảng chữ viết tay trong `crates/bubu-vi/src/collate.rs`).

## Sắp xếp (bubu-engine sort.rs)
- Thứ tự giữa các kiểu như Excel: số < chữ < TRUE/FALSE < lỗi; ô trống luôn ở cuối dù tăng hay giảm. Bằng nhau thì giữ thứ tự cũ.
- Công thức đi theo hàng, tham chiếu tương đối dời theo (như Excel).
- Chọn một ô: sắp xếp vùng dữ liệu liền quanh ô (current region), đoán dòng tiêu đề (hàng đầu toàn chữ, bên dưới có số). Ô nằm trong vùng lọc thì dùng vùng lọc, bỏ hàng tiêu đề. Chọn nhiều ô: sắp xếp đúng vùng chọn.
- Vùng có ô gộp thì báo lỗi, không sắp xếp.
- Sắp xếp khi đang lọc thì lọc lại sau đó.

## AutoFilter (bubu-engine filter.rs, bubu-xlsx autofilter.rs)
- Mỗi sheet một vùng lọc; hàng đầu có nút ▾. Tiêu chí: các giá trị (chữ đang hiển thị) bị bỏ tick ở từng cột. Hàng không đạt bị ẩn.
- Vùng lọc tự nới xuống các hàng có dữ liệu được thêm ngay dưới (như Excel). Chèn/xoá hàng cột thì vùng lọc dời theo; xoá hàng tiêu đề thì bỏ lọc.
- Cài đặt lọc nằm ngoài model IronCalc, nên mỗi thay đổi gắn một nhãn trong bước undo (patch 0003, xem 0009).
- Lưu: ghi `<autoFilter ref>` và `<filterColumn>` với danh sách giá trị được hiện (thay cho bản chép từ file gốc ở 0008). Mở: đọc lại vào engine (`bubu_xlsx::open_workbook`).

## Giới hạn đã biết
- Tiêu chí lọc kiểu khác (lớn hơn, top 10, theo màu…) của file Excel không đọc được: cột đó coi như không lọc, nhưng các hàng đang ẩn trong file vẫn ẩn.
- Dòng tổng nằm sát dưới dữ liệu được tính vào vùng lọc và bị sắp xếp chung, giống Excel. Nên để một hàng trống trước dòng tổng.
