// Menu tiếng Việt. Sprint 1 mới dựng giao diện; các mục sẽ có chức năng ở sprint sau.
import { vi } from "../../shared/i18n/vi";
import "./MenuBar.css";

export function MenuBar() {
  return (
    <nav className="menu-bar">
      {vi.menu.map((item) => (
        <span key={item} className="menu-item">
          {item}
        </span>
      ))}
    </nav>
  );
}
