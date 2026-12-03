// Dragging a sheet tab along the bar to reorder sheets.
import { useRef, useState } from "react";

const THRESHOLD_PX = 5;

/** `drop` gets the dragged sheet and the sheet whose tab it was dropped on (null: not dragged). */
export function useTabDrag(drop: (from: number, onto: number) => void) {
  const [dragging, setDragging] = useState<number | null>(null);
  const [over, setOver] = useState<number | null>(null);
  const bar = useRef<HTMLDivElement>(null);

  /** Sheet index of the tab under x (by the tabs' `data-sheet`). */
  const tabAt = (x: number): number | null => {
    const tabs = bar.current?.querySelectorAll<HTMLElement>("[data-sheet]") ?? [];
    let found: number | null = null;
    for (const t of tabs) {
      const r = t.getBoundingClientRect();
      if (x >= r.left) found = Number(t.dataset.sheet);
    }
    return found;
  };

  const start = (sheet: number, e: React.MouseEvent) => {
    const x0 = e.clientX;
    let moved = false;
    const move = (ev: MouseEvent) => {
      if (!moved && Math.abs(ev.clientX - x0) < THRESHOLD_PX) return;
      moved = true;
      setDragging(sheet);
      setOver(tabAt(ev.clientX));
    };
    const up = (ev: MouseEvent) => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      setDragging(null);
      setOver(null);
      if (!moved) return;
      const onto = tabAt(ev.clientX);
      if (onto !== null && onto !== sheet) drop(sheet, onto);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };

  return { bar, dragging, over, start };
}
