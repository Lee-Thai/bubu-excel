import { describe, expect, it } from "vitest";
import { searchOrder, stepFrom } from "./search";

const sheet = (index: number, hidden = false) => ({ index, id: index + 1, name: `S${index}`, hidden, color: null });

describe("find order", () => {
  it("starts at the current sheet and skips hidden ones", () => {
    const sheets = [sheet(0), sheet(1, true), sheet(2), sheet(3)];
    expect(searchOrder(sheets, 2, true)).toEqual([2, 3, 0]);
    expect(searchOrder(sheets, 2, false)).toEqual([2]);
  });

  it("steps forward and back, wrapping around", () => {
    const order = [1, 0];
    const found = [
      { sheet: 1, row: 2, col: 1 },
      { sheet: 1, row: 5, col: 3 },
      { sheet: 0, row: 1, col: 1 },
    ];
    expect(stepFrom(found, order, { sheet: 1, row: 1, col: 1 }, false)).toBe(0);
    expect(stepFrom(found, order, { sheet: 1, row: 2, col: 1 }, false)).toBe(1);
    expect(stepFrom(found, order, { sheet: 0, row: 1, col: 1 }, false)).toBe(0);
    expect(stepFrom(found, order, { sheet: 1, row: 2, col: 1 }, true)).toBe(2);
    expect(stepFrom([], order, { sheet: 1, row: 1, col: 1 }, false)).toBe(-1);
  });
});
