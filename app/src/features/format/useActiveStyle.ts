// Style of the active cell, reloaded when the selection or data changes (toolbar state).
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { CellStyle } from "../../shared/api/types";
import { useWorkbook } from "../../shared/state/workbook";

export function useActiveStyle(): CellStyle | null {
  const sheet = useWorkbook((s) => s.sheet);
  const row = useWorkbook((s) => s.selection.active.row);
  const col = useWorkbook((s) => s.selection.active.col);
  const version = useWorkbook((s) => s.dataVersion);
  const [style, setStyle] = useState<CellStyle | null>(null);
  useEffect(() => {
    let live = true;
    const t = window.setTimeout(() => {
      backend
        .cellStyle(sheet, row, col)
        .then((s) => live && setStyle(s))
        .catch(() => live && setStyle(null));
    }, 30);
    return () => {
      live = false;
      window.clearTimeout(t);
    };
  }, [sheet, row, col, version]);
  return style;
}
