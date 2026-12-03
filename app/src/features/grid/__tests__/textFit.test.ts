import { describe, expect, it } from "vitest";
import { excelWidth, fitNumber, ptToPx, wrapLines } from "../textFit";

const px11 = ptToPx(11);

describe("Excel number fitting", () => {
  it("measures digits as 7px at Calibri 11", () => {
    expect(excelWidth("12345678", px11)).toBe(56);
  });

  it("fits 8 digits in a default 64px column, not 9", () => {
    expect(fitNumber("12345678", false, px11, 64)).toBe("12345678");
    expect(fitNumber("123456789", false, px11, 64)).toMatch(/^#+$/);
  });

  it("shrinks General numbers like Excel", () => {
    expect(fitNumber("3.14159265358979", true, px11, 64)).toBe("3.141593");
    expect(fitNumber("123456789", true, px11, 64)).toBe("1.23E+08");
  });

  it("keeps formatted numbers that fit", () => {
    expect(fitNumber("1,404,141", false, px11, 64)).toBe("1,404,141");
    expect(fitNumber("(1,404,141.00)", false, px11, 64)).toMatch(/^#+$/);
  });
});

describe("wrapLines", () => {
  const measure = (s: string) => s.length * 7;
  it("breaks on spaces and newlines", () => {
    expect(wrapLines("Tiền mặt tại quỹ", 60, measure)).toEqual(["Tiền mặt", "tại quỹ"]);
    expect(wrapLines("a\nb", 60, measure)).toEqual(["a", "b"]);
  });
  it("splits a long word", () => {
    expect(wrapLines("abcdefghijkl", 35, measure)).toEqual(["abcde", "fghij", "kl"]);
  });
});
