// Vietnamese menu. File: Open, Save, Save As, Page Setup, Print, export to PDF/CSV; Edit: undo/redo, clipboard, Find/Replace; View: freeze panes; Insert: rows/columns;
// Insert also has page breaks. Format: Format Cells, merge commands, conditional formatting; Data: sort, AutoFilter, data validation, lookup misses.
// Other menus get items in later sprints.
import { useEffect, useRef, useState } from "react";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import { isMac } from "../../shared/platform";
import { mergeSelection, unmergeSelection } from "../format/actions";
import { useFormatDialog } from "../format/dialogState";
import { copySelection, pasteSelection } from "../clipboard/actions";
import { freeze, freezeAtActiveCell, insertAtSelection } from "../structure/actions";
import { sortSelection, toggleFilter } from "../data/actions";
import { useRulesDialog } from "../rules/dialogs";
import { goToNextMiss } from "../rules/lookupMisses";
import { exportCsv, exportPdf, insertPageBreak, printSheet, removePageBreak, usePageSetupDialog } from "../print/actions";
import "../../shared/ui/menu.css";
import "./MenuBar.css";
import { shortcut, type MenuEntry } from "../../shared/ui/menu";
import { pressClick } from "../../shared/ui/pressClick";

const key = shortcut;
const rules = () => useRulesDialog.getState();

function entries(menu: string): MenuEntry[] | null {
  const st = () => useWorkbook.getState();
  if (menu === vi.menu[0]) {
    return [
      { label: vi.fileMenu.open, shortcut: key("O"), run: () => void st().openFile() },
      { label: vi.fileMenu.save, shortcut: key("S"), run: () => void st().saveFile() },
      { label: vi.fileMenu.saveAs, shortcut: key("S", true), run: () => void st().saveFileAs() },
      { label: vi.fileMenu.pageSetup, run: () => usePageSetupDialog.getState().show(), separator: true },
      { label: vi.fileMenu.print, shortcut: key("P"), run: () => void printSheet() },
      { label: vi.fileMenu.exportPdf, run: () => void exportPdf(), separator: true },
      { label: vi.fileMenu.exportCsv, run: () => void exportCsv() },
    ];
  }
  if (menu === vi.menu[1]) {
    const m = vi.editMenu;
    return [
      { label: m.undo, shortcut: key("Z"), run: () => void st().undo() },
      { label: m.redo, shortcut: isMac ? key("Z", true) : key("Y"), run: () => void st().redo() },
      { label: m.cut, shortcut: key("X"), run: () => void copySelection(true), separator: true },
      { label: m.copy, shortcut: key("C"), run: () => void copySelection(false) },
      { label: m.paste, shortcut: key("V"), run: () => void pasteSelection("all") },
      { label: m.pasteValues, shortcut: key("V", true), run: () => void pasteSelection("values"), separator: true },
      { label: m.pasteFormulas, run: () => void pasteSelection("formulas") },
      { label: m.pasteFormats, run: () => void pasteSelection("formats") },
      { label: m.find, shortcut: key("F"), run: () => rules().show("find"), separator: true },
      { label: m.replace, shortcut: isMac ? "⌃H" : "Ctrl+H", run: () => rules().show("replace") },
    ];
  }
  if (menu === vi.menu[2]) {
    const v = vi.viewMenu;
    return [
      { label: v.freezeTopRow, run: () => void freeze(1, 0) },
      { label: v.freezeFirstCol, run: () => void freeze(0, 1) },
      { label: v.freezePanes, run: () => void freezeAtActiveCell() },
      { label: v.unfreeze, run: () => void freeze(0, 0), separator: true },
    ];
  }
  if (menu === vi.menu[3]) {
    const c = vi.contextMenu;
    return [
      { label: c.insertRows, run: () => void insertAtSelection("rows") },
      { label: c.insertCols, run: () => void insertAtSelection("cols") },
      { label: vi.print.insertBreak, run: () => void insertPageBreak(), separator: true },
      { label: vi.print.removeBreak, run: () => void removePageBreak() },
    ];
  }
  if (menu === vi.menu[4]) {
    const f = vi.formatMenu;
    return [
      { label: f.cells, shortcut: key("1"), run: () => useFormatDialog.getState().show() },
      { label: f.merge, run: () => void mergeSelection("center") },
      { label: f.unmerge, run: () => void unmergeSelection() },
      { label: f.condFormat, run: () => rules().show("condFormat"), separator: true },
    ];
  }
  if (menu === vi.menu[5]) {
    const d = vi.dataMenu;
    return [
      { label: d.sortAsc, run: () => void sortSelection(false) },
      { label: d.sortDesc, run: () => void sortSelection(true) },
      { label: d.filter, shortcut: key("L", true), run: () => void toggleFilter(), separator: true },
      { label: d.validation, run: () => rules().show("validation"), separator: true },
      { label: d.lookupMisses, run: () => goToNextMiss() },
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
      // Presses outside the window (seen at -1,-1 when another app takes focus) keep it open.
      if (e.clientX < 0 || e.clientY < 0) return;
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
                    className={e.separator ? "menu-entry menu-sep" : "menu-entry"}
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
