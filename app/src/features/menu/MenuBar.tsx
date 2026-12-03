// Vietnamese menu. Sprint 2 adds File > Open…; the other items get features in later sprints.
import { useEffect, useRef, useState } from "react";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import { isMac } from "../../shared/platform";
import "./MenuBar.css";

const FILE_MENU = vi.menu[0];

export function MenuBar() {
  const [open, setOpen] = useState<string | null>(null);
  const openFile = useWorkbook((s) => s.openFile);
  const ref = useRef<HTMLElement>(null);

  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(null);
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(null);
    window.addEventListener("mousedown", close);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("mousedown", close);
      window.removeEventListener("keydown", esc);
    };
  }, [open]);

  return (
    <nav className="menu-bar" ref={ref} onMouseDown={(e) => e.preventDefault()}>
      {vi.menu.map((item) => (
        <div key={item} className="menu-root">
          <span
            className={open === item ? "menu-item open" : "menu-item"}
            onClick={() => setOpen(open === item || item !== FILE_MENU ? null : item)}
          >
            {item}
          </span>
          {open === item && item === FILE_MENU && (
            <div className="menu-dropdown" role="menu">
              <button
                type="button"
                role="menuitem"
                className="menu-entry"
                tabIndex={-1}
                onClick={() => {
                  setOpen(null);
                  void openFile();
                }}
              >
                <span>{vi.fileMenu.open}</span>
                <span className="menu-shortcut">{isMac ? "⌘O" : "Ctrl+O"}</span>
              </button>
            </div>
          )}
        </div>
      ))}
    </nav>
  );
}
