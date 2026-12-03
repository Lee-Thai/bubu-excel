// Self-check on open: if the app computes something different from the values Excel saved,
// show a warning in the status bar; click it to list the cells and jump to each one.
import { useEffect, useRef, useState } from "react";
import type { MismatchView, ValueView } from "../../shared/api/types";
import { a1 } from "../../shared/address";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import "./ExcelCheck.css";
import { pressClick } from "../../shared/ui/pressClick";

const num = new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 10 });

function show(v: ValueView): string {
  if (v.kind === "empty") return vi.excelCheck.empty;
  if (v.kind === "number") return num.format(Number(v.text));
  return v.text;
}

export function ExcelCheck() {
  const check = useWorkbook((s) => s.check);
  const sheets = useWorkbook((s) => s.sheets);
  const goToCell = useWorkbook((s) => s.goToCell);
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => setOpen(false), [check]);
  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && setOpen(false);
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", close);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("mousedown", close);
      window.removeEventListener("keydown", esc);
    };
  }, [open]);

  if (!check || check.total === 0) return null;
  const label = (m: MismatchView) => {
    const name = sheets[m.sheet]?.name ?? `Sheet${m.sheet + 1}`;
    return `${name}!${a1(m.row, m.col)}`;
  };

  return (
    <div className="excel-check" ref={ref} {...pressClick}>
      <button type="button" className="excel-check-badge" tabIndex={-1} onClick={() => setOpen(!open)}>
        ⚠ {vi.excelCheck.mismatches(check.total)}
      </button>
      {open && (
        <div className="excel-check-panel" role="dialog" aria-label={vi.excelCheck.title}>
          <div className="excel-check-title">{vi.excelCheck.title}</div>
          <div className="excel-check-hint">{vi.excelCheck.hint}</div>
          <div className="excel-check-list">
            <table>
              <thead>
                <tr>
                  <th>{vi.excelCheck.cell}</th>
                  <th>{vi.excelCheck.excel}</th>
                  <th>{vi.excelCheck.app}</th>
                </tr>
              </thead>
              <tbody>
                {check.mismatches.map((m) => (
                  <tr key={`${m.sheet}:${m.row}:${m.col}`} data-press onClick={() => goToCell(m.sheet, m.row, m.col)}>
                    <td>{label(m)}</td>
                    <td className={m.excel.kind === "number" ? "num" : ""}>{show(m.excel)}</td>
                    <td className={m.engine.kind === "number" ? "num" : ""}>{show(m.engine)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {check.total > check.mismatches.length && (
              <div className="excel-check-more">{vi.excelCheck.more(check.total - check.mismatches.length)}</div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
