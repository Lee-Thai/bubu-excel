import { describe, expect, it } from "vitest";
import { fillTarget } from "../fillHandle";

const src = { firstRow: 2, lastRow: 3, firstCol: 2, lastCol: 2 };

describe("fillTarget", () => {
  it("stays the source inside it", () => {
    expect(fillTarget(src, 3, 2)).toEqual(src);
  });
  it("grows down or up", () => {
    expect(fillTarget(src, 8, 3)).toEqual({ ...src, lastRow: 8 });
    expect(fillTarget(src, 1, 2)).toEqual({ ...src, firstRow: 1 });
  });
  it("grows sideways when the mouse went further across", () => {
    expect(fillTarget(src, 4, 6)).toEqual({ ...src, lastCol: 6 });
    expect(fillTarget(src, 3, 1)).toEqual({ ...src, firstCol: 1 });
  });
});
