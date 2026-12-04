// Grid colours and sizes, read from tokens.css so no colour codes are hard-coded.

export const ROW_HEADER_W = 52;
export const COL_HEADER_H = 26;
export const CELL_PAD = 8;

export interface GridTheme {
  surface: string;
  text: string;
  textSecondary: string;
  gridLine: string;
  header: string;
  headerSelected: string;
  accent: string;
  selection: string;
  /** Tint of rows whose lookup key was not found, and their marker. */
  warnBg: string;
  warn: string;
  fontFamily: string;
  fontSize: string;
}

export function readTheme(): GridTheme {
  const css = getComputedStyle(document.documentElement);
  const v = (name: string) => css.getPropertyValue(name).trim();
  return {
    surface: v("--surface"),
    text: v("--text"),
    textSecondary: v("--text-secondary"),
    gridLine: v("--grid-line"),
    header: v("--header-grid"),
    headerSelected: v("--header-selected"),
    accent: v("--accent"),
    selection: v("--selection"),
    warnBg: v("--warn-bg"),
    warn: v("--warn"),
    fontFamily: v("--font-ui"),
    fontSize: v("--font-size-grid"),
  };
}
