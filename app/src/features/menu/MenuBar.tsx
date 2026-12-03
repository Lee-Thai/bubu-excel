// Vietnamese menu. File: Open, Save, Save As; Format: Format Cells, merge commands. Other menus get items in later sprints.
import { useEffect, useRef, useState } from "react";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import { isMac } from "../../shared/platform";
import { mergeSelection, unmergeSelection } from "../format/actions";
import { useFormatDialog } from "../format/dialogState";
import "./MenuBar.css";
import { pressClick } from "../../shared/ui/pressClick";

interface Entry {
  label: string;
  shortcut?: string;
  run(): void;
}

const key = (k: string, shift = false) => (isMac ? `${shift ? "⇧" : ""}⌘${k}` : `Ctrl+${shift ? "Shift+" : ""}${k}`);

function entries(menu: string): Entry[] | null {
  const st = () => useWorkbook.getState();
  if (menu === vi.menu[0]) {
    return [
      { label: vi.fileMenu.open, shortcut: key("O"), run: () => void st().openFile() },
      { label: vi.fileMenu.save, shortcut: key("S"), run: () => void st().saveFile() },
      { label: vi.fileMenu.saveAs, shortcut: key("S", true), run: () => void st().saveFileAs() },
    ];
  }
  if (menu === vi.menu[4]) {
    const f = vi.formatMenu;
    return [
      { label: f.cells, shortcut: key("1"), run: () => useFormatDialog.getState().show() },
      { label: f.mergeCenter, run: () => void mergeSelection("center") },
      { label: f.mergeAcross, run: () => void mergeSelection("across") },
      { label: f.mergeCells, run: () => void mergeSelection("cells") },
      { label: f.unmerge, run: () => void unmergeSelection() },
    ];
  }
  return null;
}

export function MenuBar() {
  const [open, setOpen] = useState<string | null>(null);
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
    <nav className="menu-bar" ref={ref} {...pressClick}>
      {vi.menu.map((item) => {
        const items = entries(item);
        return (
          <div key={item} className="menu-root">
            <span
              className={open === item ? "menu-item open" : "menu-item"}
              data-press
              onClick={() => setOpen(open === item || !items ? null : item)}
              onMouseEnter={() => open && items && setOpen(item)}
            >
              {item}
            </span>
            {open === item && items && (
              <div className="menu-dropdown" role="menu">
                {items.map((e) => (
                  <button
                    key={e.label}
                    type="button"
                    role="menuitem"
                    className="menu-entry"
                    tabIndex={-1}
                    onClick={() => {
                      setOpen(null);
                      e.run();
                    }}
                  >
                    <span>{e.label}</span>
                    {e.shortcut && <span className="menu-shortcut">{e.shortcut}</span>}
                  </button>
                ))}
              </div>
            )}
          </div>
        );
      })}
    </nav>
  );
}
