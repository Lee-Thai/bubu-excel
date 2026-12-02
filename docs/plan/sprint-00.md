# Sprint 0: Nền móng và kiểm chứng

Mục tiêu: dựng môi trường và kiểm tra giả định kỹ thuật trước khi viết nhiều code.

## Việc cần làm
- Tạo workspace Cargo theo docs/architecture.md (crate rỗng) và app Tauri 2 dùng React, TypeScript, Vite; đặt design tokens từ docs/design/design-tokens.md vào app/src/styles/tokens.css.
- Viết .gitignore loại fixtures/ và mọi file xlsx.
- Viết .github/workflows/ci.yml build và test trên macOS (aarch64) và Windows.
- Spike IronCalc: đọc 2 file mẫu trong fixtures/, in số sheet, số công thức, giá trị vài ô; ghi hàm nào thiếu, ô nào lệch, giới hạn hàng cột thực tế vào docs/decisions/0002-ironcalc-engine.md.
- Spike gõ tiếng Việt: ô input ẩn trong cửa sổ Tauri, gõ Telex và VNI trên Mac.
- Viết bubu-cli compare: mở file bằng app và bằng LibreOffice (dòng lệnh), so từng ô, in danh sách ô lệch.

## Hoàn thành khi
CI xanh trên cả hai hệ điều hành; app trống mở được; decisions/0002 nêu rõ IronCalc đọc được gì ở 2 file mẫu và còn thiếu gì.

Chỉ làm việc của sprint này. Quyết định kỹ thuật mới thì thêm file vào docs/decisions/.
