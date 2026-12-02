// Tab sheet. Thêm, xoá, đổi tên sheet làm ở Sprint 4.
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
          // Chuyển sheet ngay khi nhấn chuột (như Excel), không chờ "click": trong
          // WKWebView sự kiện click đôi khi bị mất nên phải bấm hai lần.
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
