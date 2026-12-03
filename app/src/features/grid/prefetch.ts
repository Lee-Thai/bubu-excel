// Loads the other sheets while the app is idle, so that even their first visit shows
// at once. One sheet at a time, nearest tabs first; nothing runs while a file is being
// opened, recalculated or saved, or while a cell is being edited.
import { useWorkbook } from "../../shared/state/workbook";
import type { Viewport } from "./draw";
import { isFresh, loadSheetView, sheetKey, type SheetView } from "./sheetViews";

/** Quiet time after the last change before loading starts, and the pause between sheets. */
export const IDLE_MS = 400;
const GAP_MS = 60;
/** Sheets kept ready around the current one (each holds a few thousand cells). */
const MAX_AHEAD = 30;

interface State {
  book: number;
  sheet: number;
  sheets: { id: number; hidden: boolean }[];
  layoutVersion: number;
  dataVersion: number;
}

/** What the prefetcher needs from the grid. */
export interface PrefetchHost {
  views: Map<string, SheetView>;
  vp: Viewport;
  isShowing(key: string): boolean;
}

/** The nearest visible sheet that is not ready yet. */
export function nextToPrefetch(st: State, views: Map<string, SheetView>): { sheet: number; key: string } | null {
  const near = st.sheets
    .map((s, sheet) => ({ sheet, key: `${st.book}:${s.id}`, hidden: s.hidden }))
    .filter((s) => !s.hidden && s.sheet !== st.sheet)
    .sort((a, b) => Math.abs(a.sheet - st.sheet) - Math.abs(b.sheet - st.sheet) || b.sheet - a.sheet)
    .slice(0, MAX_AHEAD);
  return near.find((s) => !isFresh(views.get(s.key), s.sheet, st.layoutVersion, st.dataVersion)) ?? null;
}

export class Prefetcher {
  private timer: ReturnType<typeof setTimeout> | undefined;
  private running = false;
  private stopped = false;

  constructor(private host: PrefetchHost) {}

  /** Call after every change: waits for a quiet moment before loading. */
  schedule(delay = IDLE_MS) {
    this.stopped = false;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.step(), delay);
  }

  stop() {
    this.stopped = true;
    clearTimeout(this.timer);
  }

  private async step() {
    const st = useWorkbook.getState();
    const current = sheetKey(st);
    if (this.running || st.busy || st.editing) return;
    // The current sheet comes first.
    if (current === null || !this.host.isShowing(current)) return;
    const next = nextToPrefetch(st, this.host.views);
    if (!next) return;
    this.running = true;
    try {
      const view = await loadSheetView(next.sheet, st.layoutVersion, st.dataVersion, this.host.vp, this.host.views.get(next.key));
      const now = useWorkbook.getState();
      const outdated = now.book !== st.book || now.layoutVersion !== st.layoutVersion || now.dataVersion !== st.dataVersion;
      // The user may have visited the sheet meanwhile: what the grid kept is newer.
      const visited = this.host.isShowing(next.key) || isFresh(this.host.views.get(next.key), next.sheet, st.layoutVersion, st.dataVersion);
      if (!outdated && !visited) this.host.views.set(next.key, view);
    } catch {
      // Only a head start: visiting the sheet loads it again and reports the error.
      return;
    } finally {
      this.running = false;
    }
    if (!this.stopped) this.schedule(GAP_MS);
  }
}
