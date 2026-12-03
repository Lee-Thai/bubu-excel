import { describe, expect, it } from "vitest";
import { adjustDecimals, buildFormat, DEFAULT_OPTIONS, readFormat } from "../numberFormats";

const o = DEFAULT_OPTIONS;

describe("number formats", () => {
  it("builds the dialog's formats", () => {
    expect(buildFormat({ ...o, category: "number", decimals: 0, negative: "parens" })).toBe("#,##0_);(#,##0)");
    expect(buildFormat({ ...o, category: "number", decimals: 2, negative: "red" })).toBe("#,##0.00;[Red]-#,##0.00");
    expect(buildFormat({ ...o, category: "currency", decimals: 0 })).toBe('#,##0 "₫"');
    expect(buildFormat({ ...o, category: "accounting", decimals: 0 })).toBe(
      '_-* #,##0 "₫"_-;-* #,##0 "₫"_-;_-* "-" "₫"_-;_-@_-',
    );
    expect(buildFormat({ ...o, category: "percent", decimals: 1 })).toBe("0.0%");
    expect(buildFormat({ ...o, category: "date" })).toBe("dd/mm/yyyy");
  });

  it("reads back what it builds", () => {
    for (const f of ["#,##0_);(#,##0)", '#,##0 "₫"', "0.0%", "dd/mm/yyyy", "General", "@"]) {
      expect(buildFormat(readFormat(f))).toBe(f);
    }
    expect(readFormat("[Blue]0.000").category).toBe("custom");
  });

  it("adds and removes decimals", () => {
    expect(adjustDecimals("#,##0", 1)).toBe("#,##0.0");
    expect(adjustDecimals("#,##0.00_);(#,##0.00)", -1)).toBe("#,##0.0_);(#,##0.0)");
    expect(adjustDecimals("0.0%", -1)).toBe("0%");
    expect(adjustDecimals("General", 1)).toBe("0.0");
  });
});
