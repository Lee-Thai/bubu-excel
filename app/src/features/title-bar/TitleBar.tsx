// Dark title bar on Mac (the window uses titleBarStyle Overlay, so the macOS close/minimise buttons
// sit over the left corner). Windows uses the OS title bar, so this is not shown there.
import { vi } from "../../shared/i18n/vi";
import { isWindows } from "../../shared/platform";
import "./TitleBar.css";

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
