import { describe, expect, it } from "vitest";
import { textMatcher } from "./search";

describe("textMatcher", () => {
  it("ignores case and the encoding of diacritics", () => {
    const m = textMatcher(" ĐỨC ");
    expect(m("Đặng Đức")).toBe(true);
    expect(m("Đặng Đức".normalize("NFD"))).toBe(true);
    expect(textMatcher("việt")("Việt Nam")).toBe(true);
  });

  it("keeps diacritics significant and matches everything for an empty query", () => {
    expect(textMatcher("duc")("Đức")).toBe(false);
    expect(textMatcher("an")("Ánh")).toBe(false);
    expect(textMatcher("  ")("bất kỳ")).toBe(true);
  });
});
