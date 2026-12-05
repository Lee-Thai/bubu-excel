// Status bar: mode (Ready/Enter/Edit), the Excel self-check warning, unmatched lookup keys, and Count and Sum of the selection.
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { StatsView } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { isSingleCell, selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import { ExcelCheck } from "../excel-check/ExcelCheck";
import { LookupMissBadge } from "../rules/LookupMissBadge";
import "./StatusBar.css";

const num = new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 6 });

export function StatusBar() {
  const editing = useWorkbook((s) => s.editing);
  const selection = useWorkbook((s) => s.selection);
  const sheet = useWorkbook((s) => s.sheet);
  const version = useWorkbook((s) => s.dataVersion);
  const [stats, setStats] = useState<StatsView | null>(null);

  useEffect(() => {
    if (isSingleCell(selection)) {
      setStats(null);
      return;
    }
    let alive = true;
    const t = window.setTimeout(() => {
      backend
        .selectionStats(sheet, [selectionRange(selection)])
        .then((s) => alive && setStats(s))
        .catch((e) => useWorkbook.getState().reportError(e));
    }, 80);
    return () => {
      alive = false;
      window.clearTimeout(t);
    };
  }, [selection, sheet, version]);

  const busy = useWorkbook((s) => s.busy);
  const mode = editing
    ? editing.source === "type"
      ? vi.status.enter
      : vi.status.edit
    : busy
      ? vi.status[busy]
      : vi.status.ready;
  const parts: string[] = [];
  if (stats && stats.count > 0) {
    parts.push(`${vi.status.count}: ${num.format(stats.count)}`);
    if (stats.numericCount > 0) parts.push(`${vi.status.sum}: ${num.format(stats.sum)}`);
  }

  return (
    <footer className="status-bar">
      <span className="status-left">
        <span>{mode}</span>
        <ExcelCheck />
        <LookupMissBadge />
      </span>
      <span>{parts.join("  ·  ")}</span>
      <span>100%</span>
    </footer>
  );
}
