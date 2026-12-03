import { describe, expect, it } from "vitest";
import { loadSheetView, sheetKey } from "./sheetViews";

const vp = { width: 800, height: 600, scrollX: 0, scrollY: 0, freezeRows: 0, freezeCols: 0 };

describe("sheet views", () => {
  it("identifies a sheet by its id, not its position or name", () => {
    expect(sheetKey({ book: 2, sheet: 1, sheets: [{ id: 4 }, { id: 9 }] })).toBe("2:9");
    expect(sheetKey({ book: 0, sheet: 0, sheets: [] })).toBeNull();
  });

  it("loads a sheet completely, at the scroll position it was left at", async () => {
    const view = await loadSheetView(0, 3, 7, vp, { scrollX: 0, scrollY: 20_000 });
    expect(view.layoutKey).toBe("0:3");
    expect(view.scrollY).toBe(20_000);
    // Row 1001 is at the top of the window (20px rows).
    expect(view.cache.covers({ firstRow: 1001, lastRow: 1025, firstCol: 1, lastCol: 10 }, 7, 0)).toBe(true);
  });
});
