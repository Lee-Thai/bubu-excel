// Text measuring like Excel: when a number fits its column, whether to show ####,
// how General numbers shrink, and how wrapped text breaks into lines.
// Excel decides with Calibri's hinted widths at 96 dpi; the grid font may differ
// (Calibri is often not installed), so fitting uses these widths, not the canvas.

/** Advance widths of Calibri in em (from the font's hmtx table). */
const CALIBRI_EM: Record<string, number> = {
  ".": 0.2524,
  ",": 0.2495,
  "-": 0.306,
  "(": 0.303,
  ")": 0.303,
  "%": 0.714,
  " ": 0.226,
  E: 0.543,
  "/": 0.385,
  ":": 0.268,
  "#": 0.498,
};
const DIGIT_EM = 0.5068;

/** Excel's cell padding (left + right) in pixels. */
export const EXCEL_PAD = 5;

/** Points -> pixels at 96 dpi. */
export const ptToPx = (pt: number) => (pt * 96) / 72;

/** Line height Excel uses for a font size (11pt -> 20px, its default row). */
export const lineHeight = (fontPx: number) => Math.round(fontPx * 1.3636);

/** Width Excel gives `text` at `fontPx` (each glyph rounded to whole pixels, as hinting does). */
export function excelWidth(text: string, fontPx: number): number {
  let w = 0;
  for (const ch of text) {
    const em = ch >= "0" && ch <= "9" ? DIGIT_EM : (CALIBRI_EM[ch] ?? DIGIT_EM);
    w += Math.round(em * fontPx);
  }
  return w;
}

export function fitsExcel(text: string, fontPx: number, cellPx: number): boolean {
  return excelWidth(text, fontPx) <= cellPx - EXCEL_PAD;
}

/** Excel's scientific notation: 1.23E+08. */
function scientific(n: number, digits: number): string {
  const [m, e] = n.toExponential(digits).split("e");
  const exp = Number(e);
  return `${m}E${exp < 0 ? "-" : "+"}${String(Math.abs(exp)).padStart(2, "0")}`;
}

/** What a number shows in a cell `cellPx` wide: General numbers drop decimals,
 *  then switch to scientific notation; anything else that does not fit becomes ####. */
export function fitNumber(text: string, general: boolean, fontPx: number, cellPx: number): string {
  if (fitsExcel(text, fontPx, cellPx)) return text;
  const n = Number(text);
  if (general && Number.isFinite(n)) {
    const decimals = text.includes(".") && !/e/i.test(text) ? text.split(".")[1].length : 0;
    for (let d = decimals - 1; d >= 0; d--) {
      const t = String(Number(n.toFixed(d)));
      if (!/e/i.test(t) && fitsExcel(t, fontPx, cellPx)) return t;
    }
    for (let d = 5; d >= 0; d--) {
      const t = scientific(n, d).replace(/\.?0+E/, "E");
      if (fitsExcel(t, fontPx, cellPx)) return t;
    }
  }
  const hash = Math.max(1, Math.floor((cellPx - EXCEL_PAD) / Math.max(1, excelWidth("#", fontPx))));
  return "#".repeat(hash);
}

/** Breaks text into lines no wider than `maxW` (newlines always break; long words are split). */
export function wrapLines(text: string, maxW: number, measure: (s: string) => number): string[] {
  const out: string[] = [];
  for (const para of text.split("\n")) {
    let line = "";
    for (const word of para.split(/(?<=\s)/)) {
      const next = line + word;
      if (line && measure(next.trimEnd()) > maxW) {
        out.push(line.trimEnd());
        line = "";
      }
      // A single word longer than the line: split it by characters.
      let w = line ? line + word : word;
      while (measure(w.trimEnd()) > maxW && w.length > 1) {
        let cut = w.length - 1;
        while (cut > 1 && measure(w.slice(0, cut)) > maxW) cut--;
        out.push(w.slice(0, cut));
        w = w.slice(cut);
      }
      line = w;
    }
    out.push(line.trimEnd());
  }
  return out;
}
