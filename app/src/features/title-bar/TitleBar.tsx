// Thanh tiêu đề tối trên Mac (cửa sổ dùng titleBarStyle Overlay, nút đóng/thu nhỏ của macOS
// nằm đè lên góc trái). Windows dùng thanh tiêu đề của hệ điều hành nên không hiện.
import { vi } from "../../shared/i18n/vi";
import "./TitleBar.css";

const isWindows = navigator.userAgent.includes("Windows");

export function TitleBar({ fileName }: { fileName: string }) {
  if (isWindows) return null;
  return (
    <header className="title-bar" data-tauri-drag-region>
      <span className="title-bar-text" data-tauri-drag-region>
        {fileName} - {vi.appName}
      </span>
    </header>
  );
}
