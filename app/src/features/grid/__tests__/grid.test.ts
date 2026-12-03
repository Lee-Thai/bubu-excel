import { describe, expect, it } from "vitest";
import { MAX_ROWS, a1, columnLetters } from "../../../shared/address";
import { inSelection, selectRows, selectionRange, single } from "../../../shared/state/selection";
import { AxisSizes } from "../geometry";
import { navigate, TabReturn } from "../keys";
import { rangeToLoad } from "../panes";

describe("AxisSizes", () => {
  it("tính vị trí với kích thước đã đổi", () => {
    const cols = new AxisSizes(16_384, 112, [[1, 280]]);
    expect(cols.start(1)).toBe(0);
    expect(cols.start(2)).toBe(280);
    expect(cols.start(3)).toBe(392);
    cols.set(3, 50);
    expect(cols.end(3)).toBe(442);
    expect(cols.start(4)).toBe(442);
    expect(cols.indexAt(0)).toBe(1);
    expect(cols.indexAt(279)).toBe(1);
    expect(cols.indexAt(280)).toBe(2);
    expect(cols.indexAt(441)).toBe(3);
    expect(cols.indexAt(442)).toBe(4);
  });

  it("xử lý 1 triệu hàng", () => {
    const rows = new AxisSizes(MAX_ROWS, 26);
    expect(rows.total()).toBe(MAX_ROWS * 26);
    expect(rows.indexAt(26 * 99_999 + 5)).toBe(100_000);
    expect(rows.indexAt(1e12)).toBe(MAX_ROWS);
  });
});

describe("địa chỉ", () => {
  it("đổi số cột sang chữ", () => {
    expect(columnLetters(1)).toBe("A");
    expect(columnLetters(28)).toBe("AB");
    expect(columnLetters(16_384)).toBe("XFD");
    expect(a1(7, 5)).toBe("E7");
  });
});

describe("vùng chọn và phím", () => {
  const k = (key: string, shift = false, mod = false) => ({ key, shift, mod });

  it("mũi tên, Enter, Tab di chuyển ô", () => {
    const s = single({ row: 5, col: 5 });
    expect(navigate(s, k("ArrowUp"), 20)?.active).toEqual({ row: 4, col: 5 });
    expect(navigate(s, k("Enter"), 20)?.active).toEqual({ row: 6, col: 5 });
    expect(navigate(s, k("Enter", true), 20)?.active).toEqual({ row: 4, col: 5 });
    expect(navigate(s, k("Tab"), 20)?.active).toEqual({ row: 5, col: 6 });
    expect(navigate(single({ row: 1, col: 1 }), k("ArrowLeft"), 20)?.active).toEqual({ row: 1, col: 1 });
    expect(navigate(s, k("a"), 20)).toBeNull();
  });

  it("Shift+mũi tên mở rộng vùng, active giữ nguyên", () => {
    const s = navigate(single({ row: 2, col: 2 }), k("ArrowDown", true), 20)!;
    const s2 = navigate(s, k("ArrowRight", true), 20)!;
    expect(s2.active).toEqual({ row: 2, col: 2 });
    expect(selectionRange(s2)).toEqual({ firstRow: 2, lastRow: 3, firstCol: 2, lastCol: 3 });
  });

  it("Ctrl+Home về A1, Ctrl+mũi tên tới mép sheet", () => {
    const s = single({ row: 50, col: 9 });
    expect(navigate(s, k("Home", false, true), 20)?.active).toEqual({ row: 1, col: 1 });
    expect(navigate(s, k("ArrowDown", false, true), 20)?.active).toEqual({ row: MAX_ROWS, col: 9 });
  });

  it("chọn cả hàng phủ mọi cột", () => {
    const s = selectRows(single({ row: 1, col: 1 }), 7, false, 1);
    expect(inSelection(s, 7, 16_000)).toBe(true);
    expect(inSelection(s, 8, 1)).toBe(false);
    const s2 = selectRows(s, 9, true, 1);
    expect(selectionRange(s2).lastRow).toBe(9);
  });
});

describe("Tab then Enter", () => {
  it("returns to the column where the Tabs started", () => {
    const t = new TabReturn();
    let sel = single({ row: 2, col: 1 });
    const press = (key: string) => {
      const k = { key, shift: false, mod: false };
      sel = t.apply(sel, k, navigate(sel, k, 10)) ?? sel;
    };
    press("Tab");
    press("Tab");
    expect(sel.active).toEqual({ row: 2, col: 3 });
    press("Enter");
    expect(sel.active).toEqual({ row: 3, col: 1 });
    // Without Tabs, Enter just goes down; an arrow forgets the start.
    press("Tab");
    press("ArrowRight");
    press("Enter");
    expect(sel.active).toEqual({ row: 4, col: 3 });
  });
});

describe("frozen panes", () => {
  it("load the frozen rows and columns however far the sheet is scrolled", () => {
    const vp = { width: 800, height: 600, scrollX: 5000, scrollY: 9000, freezeRows: 6, freezeCols: 4 };
    const v = { firstRow: 400, lastRow: 430, firstCol: 70, lastCol: 80 };
    expect(rangeToLoad(v, vp)).toEqual({ firstRow: 1, lastRow: 430, firstCol: 1, lastCol: 80 });
    expect(rangeToLoad(v, { ...vp, freezeRows: 0, freezeCols: 0 })).toEqual(v);
  });
});
