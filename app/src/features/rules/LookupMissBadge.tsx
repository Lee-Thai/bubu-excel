// Status bar count of rows whose lookup key was not found; a click goes to the next one.
import { useEffect } from "react";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import { pressClick } from "../../shared/ui/pressClick";
import { goToNextMiss, useLookupMisses } from "./lookupMisses";
import "./LookupMissBadge.css";

const num = new Intl.NumberFormat("vi-VN");

export function LookupMissBadge() {
  const sheet = useWorkbook((s) => s.sheet);
  const book = useWorkbook((s) => s.book);
  const version = useWorkbook((s) => s.dataVersion);
  const busy = useWorkbook((s) => s.busy);
  const misses = useLookupMisses();

  useEffect(() => {
    // While the file is opening the engine has not computed anything yet.
    if (busy === "opening") return;
    const t = window.setTimeout(() => void useLookupMisses.getState().load(`${book}:${sheet}:${version}:${busy ?? ""}`, sheet), 120);
    return () => window.clearTimeout(t);
  }, [book, sheet, version, busy]);

  if (misses.sheet !== sheet || misses.rows.length === 0) return null;

  return (
    <button type="button" className="miss-badge" tabIndex={-1} title={vi.lookupMisses.hint(misses.cells)} onClick={goToNextMiss} {...pressClick}>
      ⚠ {vi.lookupMisses.badge(num.format(misses.rows.length))}
    </button>
  );
}
