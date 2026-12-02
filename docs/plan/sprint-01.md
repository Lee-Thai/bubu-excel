# Sprint 1: Khung app và lưới

Mục tiêu: cửa sổ chính đúng thiết kế, lưới nhập liệu được.

## Việc cần làm
- Dựng bố cục: thanh tiêu đề, menu tiếng Việt, thanh công cụ, thanh công thức, lưới, tab sheet, thanh trạng thái (artboard Main trong docs/design/reference).
- Grid canvas: cuộn ảo hoá, tiêu đề cột và số hàng, đường kẻ ô, ô đang chọn có khung xanh.
- Chọn ô, chọn vùng, chọn cả hàng hoặc cột (số hàng đổi nền xanh, cả hàng có khung viền; artboard RowSelect); kéo đổi kích thước cột và hàng.
- Nhập liệu qua ô input ẩn; Enter, Tab, mũi tên di chuyển; thanh công thức đồng bộ với ô.
- Lưu giá trị vào mô hình Rust qua lệnh Tauri (set_cell, get_range).

## Hoàn thành khi
giao diện khớp artboard Cửa sổ chính và Chọn hàng; gõ "Nguyễn Văn Á" bằng Telex ra đúng; cuộn 100.000 hàng mượt.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
