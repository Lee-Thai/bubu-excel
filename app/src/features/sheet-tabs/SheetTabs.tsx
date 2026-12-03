// Sheet tabs: switch, add, rename (double-click), right-click menu, drag to reorder, tab colour.
import { useEffect, useRef, useState } from "react";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import { openContextMenu } from "../context-menu/ContextMenu";
import { ColorGrid } from "../format/ColorGrid";
import type { MenuEntry } from "../../shared/ui/menu";
import { addSheet, deleteSheet, moveSheet, renameSheet, setSheetColor, setSheetHidden } from "./actions";
import { useTabDrag } from "./useTabDrag";
import "./SheetTabs.css";

export function SheetTabs() {
  const sheets = useWorkbook((s) => s.sheets);
  const current = useWorkbook((s) => s.sheet);
  const setSheet = useWorkbook((s) => s.setSheet);
  const [renaming, setRenaming] = useState<number | null>(null);
  const [colorFor, setColorFor] = useState<{ sheet: number; x: number; y: number } | null>(null);
  const drag = useTabDrag((from, onto) => void moveSheet(from, onto));

  const menu = (sheet: number, e: React.MouseEvent) => {
    e.preventDefault();
    if (sheet !== current) setSheet(sheet);
    const hidden = sheets.filter((s) => s.hidden);
    const entries: MenuEntry[] = [
      { label: vi.sheetTabs.rename, run: () => setRenaming(sheet) },
      { label: vi.sheetTabs.delete, run: () => void deleteSheet(sheet) },
      { label: vi.sheetTabs.color, run: () => setColorFor({ sheet, x: e.clientX, y: e.clientY }) },
      { label: vi.sheetTabs.hide, run: () => void setSheetHidden(sheet, true), separator: true },
      ...hidden.map((h) => ({ label: vi.sheetTabs.unhide(h.name), run: () => void setSheetHidden(h.index, false) })),
    ];
    openContextMenu(e.clientX, e.clientY, entries);
  };

  return (
    <div className="sheet-tabs" ref={drag.bar} onMouseDown={(e) => renaming === null && e.preventDefault()}>
      <button
        type="button"
        className="sheet-add"
        aria-label={vi.sheetTabs.add}
        title={vi.sheetTabs.add}
        tabIndex={-1}
        onMouseDown={(e) => e.button === 0 && void addSheet()}
      >
        +
      </button>
      {sheets
        .filter((s) => !s.hidden)
        .map((s) =>
          renaming === s.index ? (
            <RenameBox key={s.index} name={s.name} done={(name) => {
              setRenaming(null);
              if (name !== null) void renameSheet(s.index, name);
            }} />
          ) : (
            <button
              type="button"
              key={s.index}
              data-sheet={s.index}
              tabIndex={-1}
              className={[
                "sheet-tab",
                s.index === current ? "active" : "",
                drag.over === s.index && drag.dragging !== s.index ? "drop-target" : "",
              ].join(" ")}
              style={s.color ? ({ "--tab-color": s.color } as React.CSSProperties) : undefined}
              // Switch sheets on mouse down (like Excel) rather than waiting for "click": in
              // WKWebView the click event is sometimes lost, forcing a second click.
              onMouseDown={(e) => {
                if (e.button !== 0) return;
                if (s.index !== current) setSheet(s.index);
                drag.start(s.index, e);
              }}
              onDoubleClick={() => setRenaming(s.index)}
              onContextMenu={(e) => menu(s.index, e)}
            >
              {s.name}
            </button>
          ),
        )}
      {colorFor && (
        <ColorPopover
          x={colorFor.x}
          y={colorFor.y}
          value={sheets.find((s) => s.index === colorFor.sheet)?.color ?? null}
          close={() => setColorFor(null)}
          pick={(c) => {
            setColorFor(null);
            void setSheetColor(colorFor.sheet, c);
          }}
        />
      )}
    </div>
  );
}

/** Inline box for a new sheet name: Enter keeps it, Esc cancels, leaving the box keeps it. */
function RenameBox({ name, done }: { name: string; done(name: string | null): void }) {
  const ref = useRef<HTMLInputElement>(null);
  const finished = useRef(false);
  useEffect(() => {
    ref.current?.focus();
    ref.current?.select();
  }, []);
  const finish = (value: string | null) => {
    if (finished.current) return;
    finished.current = true;
    done(value);
  };
  return (
    <input
      ref={ref}
      className="sheet-tab sheet-rename"
      data-own-keys
      defaultValue={name}
      size={Math.max(6, name.length + 2)}
      maxLength={31}
      onMouseDown={(e) => e.stopPropagation()}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") finish(e.currentTarget.value);
        if (e.key === "Escape") finish(null);
      }}
      onBlur={(e) => finish(e.currentTarget.value)}
    />
  );
}

/** Colour choices for a tab, opened from the right-click menu above the tab bar. */
function ColorPopover(p: { x: number; y: number; value: string | null; close(): void; pick(c: string | null): void }) {
  const ref = useRef<HTMLDivElement>(null);
  const { close } = p;
  useEffect(() => {
    const outside = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) close();
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && close();
    window.addEventListener("mousedown", outside, true);
    window.addEventListener("keydown", esc, true);
    return () => {
      window.removeEventListener("mousedown", outside, true);
      window.removeEventListener("keydown", esc, true);
    };
  }, [close]);
  return (
    <div ref={ref} className="sheet-color-popover" style={{ left: p.x, bottom: window.innerHeight - p.y + 4 }}>
      <ColorGrid value={p.value} noneLabel={vi.sheetTabs.noColor} onPick={p.pick} />
    </div>
  );
}
