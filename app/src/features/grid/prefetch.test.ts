import { afterEach, describe, expect, it, vi } from "vitest";
import { backend } from "../../shared/api/backend";
import { useWorkbook } from "../../shared/state/workbook";
import { IDLE_MS, nextToPrefetch, Prefetcher } from "./prefetch";
import { isFresh, loadSheetView, type SheetView } from "./sheetViews";

const vp = { width: 800, height: 600, scrollX: 0, scrollY: 0, freezeRows: 0, freezeCols: 0 };
const sheet = (id: number, hidden = false) => ({ id, hidden });
const state = { book: 0, sheet: 1, sheets: [sheet(1), sheet(2), sheet(3), sheet(4, true), sheet(5)], layoutVersion: 0, dataVersion: 0 };

afterEach(() => vi.useRealTimers());

describe("prefetch", () => {
  it("picks the nearest sheet that is not ready, skipping hidden ones", async () => {
    const views = new Map<string, SheetView>();
    expect(nextToPrefetch(state, views)?.key).toBe("0:3");
    views.set("0:3", await loadSheetView(2, 0, 0, vp, undefined));
    expect(nextToPrefetch(state, views)?.key).toBe("0:1");
    views.set("0:1", await loadSheetView(0, 0, 0, vp, undefined));
    expect(nextToPrefetch(state, views)?.key).toBe("0:5");
    // After an edit the ones loaded before are out of date.
    expect(nextToPrefetch({ ...state, dataVersion: 1 }, views)?.key).toBe("0:3");
  });

  it("loads the other sheets one after another while idle", async () => {
    await backend.addSheet(0);
    await backend.addSheet(1);
    await useWorkbook.getState().loadSheets();
    const st = useWorkbook.getState();
    const views = new Map<string, SheetView>();
    vi.useFakeTimers();
    const prefetcher = new Prefetcher({ views, vp, isShowing: (key) => key === `${st.book}:${st.sheets[0].id}` });
    prefetcher.schedule();
    await vi.advanceTimersByTimeAsync(IDLE_MS - 1);
    expect(views.size).toBe(0);
    await vi.advanceTimersByTimeAsync(1000);
    expect(views.size).toBe(2);
    expect(isFresh(views.get(`${st.book}:${st.sheets[2].id}`), 2, st.layoutVersion, st.dataVersion)).toBe(true);
  });
});
