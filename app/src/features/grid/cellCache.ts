// Bộ nhớ đệm các ô quanh vùng đang nhìn thấy, tải từ Rust theo từng khối.
import type { CellView, RangeArg } from "../../shared/api/types";

export class CellCache {
  private cells = new Map<string, CellView>();
  region: RangeArg | null = null;
  version = -1;
  sheet = -1;

  get(row: number, col: number): CellView | undefined {
    return this.cells.get(`${row}:${col}`);
  }

  covers(r: RangeArg, version: number, sheet: number): boolean {
    const g = this.region;
    return (
      g !== null &&
      this.version === version &&
      this.sheet === sheet &&
      r.firstRow >= g.firstRow &&
      r.lastRow <= g.lastRow &&
      r.firstCol >= g.firstCol &&
      r.lastCol <= g.lastCol
    );
  }

  replace(region: RangeArg, cells: CellView[], version: number, sheet: number) {
    this.cells = new Map(cells.map((c) => [`${c.row}:${c.col}`, c]));
    this.region = region;
    this.version = version;
    this.sheet = sheet;
  }
}
