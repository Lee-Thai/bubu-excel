// Cache of the cells around the visible area, loaded from Rust in blocks.
import type { CellStyle, CellView, RangeArg, RangeData } from "../../shared/api/types";

export interface CachedCell extends CellView {
  s: CellStyle;
}

export class CellCache {
  private cells = new Map<string, CachedCell>();
  region: RangeArg | null = null;
  version = -1;
  sheet = -1;

  get(row: number, col: number): CachedCell | undefined {
    return this.cells.get(`${row}:${col}`);
  }

  /** Whether the cell holds a value (empty cells with only a fill or borders do not). */
  hasValue(row: number, col: number): boolean {
    const c = this.get(row, col);
    return c !== undefined && c.kind !== "empty";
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

  replace(region: RangeArg, data: RangeData, version: number, sheet: number) {
    this.cells = new Map(data.cells.map((c) => [`${c.row}:${c.col}`, { ...c, s: data.styles[c.style] }]));
    this.region = region;
    this.version = version;
    this.sheet = sheet;
  }
}
