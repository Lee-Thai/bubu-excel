// Sheet tabs. Adding, deleting and renaming sheets comes in Sprint 4.
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import "./SheetTabs.css";

export function SheetTabs() {
  const sheets = useWorkbook((s) => s.sheets);
  const current = useWorkbook((s) => s.sheet);
  const setSheet = useWorkbook((s) => s.setSheet);
  return (
    <div className="sheet-tabs" onMouseDown={(e) => e.preventDefault()}>
      <button type="button" className="sheet-add" aria-label={vi.sheetTabs.add} title={vi.sheetTabs.add} tabIndex={-1}>
        +
      </button>
      {sheets.filter((s) => !s.hidden).map((s) => (
        <button
          type="button"
          key={s.index}
          tabIndex={-1}
          className={s.index === current ? "sheet-tab active" : "sheet-tab"}
          // Switch sheets on mouse down (like Excel) rather than waiting for "click": in
          // WKWebView the click event is sometimes lost, forcing a second click.
          onMouseDown={(e) => {
            if (e.button === 0 && s.index !== current) setSheet(s.index);
          }}
        >
          {s.name}
        </button>
      ))}
    </div>
  );
}
