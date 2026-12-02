// Cell addresses and sheet limits (same as Excel).

export const MAX_ROWS = 1_048_576;
export const MAX_COLS = 16_384;

/** 1 -> "A", 27 -> "AA". */
export function columnLetters(col: number): string {
  let s = "";
  while (col > 0) {
    const rem = (col - 1) % 26;
    s = String.fromCharCode(65 + rem) + s;
    col = Math.floor((col - 1) / 26);
  }
  return s;
}

export function a1(row: number, col: number): string {
  return `${columnLetters(col)}${row}`;
}
