import { describe, expect, it } from "vitest";
import { defaultPageSetup } from "../../shared/api/mockPrint";
import { vi } from "../../shared/i18n/vi";
import { fromDraft, toDraft } from "./draft";

describe("page setup draft", () => {
  it("shows margins in cm and breaks as lists", () => {
    const view = defaultPageSetup();
    view.setup.colBreaks = [3, 28];
    view.setup.rowBreaks = [20, 40];
    const d = toDraft(view);
    expect(d.margins.left).toBe("1.78");
    expect(d.colBreaks).toBe("C, AB");
    expect(d.rowBreaks).toBe("20, 40");
  });

  it("reads typed values back", () => {
    const d = toDraft(defaultPageSetup());
    const out = fromDraft({ ...d, fit: true, wide: "1", tall: "0", margins: { ...d.margins, top: "2,54" }, colBreaks: "c f", rowBreaks: "" });
    if (typeof out === "string") throw new Error(out);
    expect(out.setup.scaling).toEqual({ kind: "fit", wide: 1, tall: 0 });
    expect(out.setup.margins.top).toBeCloseTo(1);
    expect(out.setup.colBreaks).toEqual([3, 6]);
    expect(out.setup.rowBreaks).toEqual([]);
  });

  it("names the field that cannot be read", () => {
    const d = toDraft(defaultPageSetup());
    expect(fromDraft({ ...d, percent: "5" })).toBe(vi.print.percent);
    expect(fromDraft({ ...d, rowBreaks: "1, x" })).toBe(vi.print.rowBreaks);
    expect(fromDraft({ ...d, colBreaks: "1" })).toBe(vi.print.colBreaks);
  });
});
