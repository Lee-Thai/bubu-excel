// What the grid needs to show a sheet: its layout and the cells around the visible
// area. A sheet is loaded completely before it replaces the one on screen, and sheets
// seen before are kept so going back to them is instant.
import { MAX_COLS, MAX_ROWS } from "../../shared/address";
import { backend } from "../../shared/api/backend";
import type { FilterView, LayoutView, RangeArg } from "../../shared/api/types";
import { CellCache } from "./cellCache";
import { visibleRange, type Viewport } from "./draw";
import { AxisSizes } from "./geometry";
import { MergedCells } from "./merged";
import { rangeToLoad } from "./panes";

const FETCH_MARGIN_ROWS = 80;
const FETCH_MARGIN_COLS = 12;

export interface SheetLayoutParts {
  cols: AxisSizes;
  rows: AxisSizes;
  customRows: Set<number>;
  merged: MergedCells;
  freezeRows: number;
  freezeCols: number;
}

export interface SheetView extends SheetLayoutParts {
  filter: FilterView | null;
  cache: CellCache;
  /** `sheet:layoutVersion` the layout was loaded for. */
  layoutKey: string;
  scrollX: number;
  scrollY: number;
}

/** Whether a kept view still matches the data and can be shown without loading. */
export function isFresh(view: SheetView | undefined, sheet: number, layoutVersion: number, dataVersion: number): boolean {
  return view !== undefined && view.layoutKey === `${sheet}:${layoutVersion}` && view.cache.sheet === sheet && view.cache.version === dataVersion;
}

/** Identifies the sheet on screen, also after it is renamed or moved. */
export function sheetKey(st: { book: number; sheet: number; sheets: { id: number }[] }): string | null {
  const info = st.sheets[st.sheet];
  return info ? `${st.book}:${info.id}` : null;
}

export function layoutParts(l: LayoutView): SheetLayoutParts {
  const sizes = (runs: LayoutView["columns"]) => {
    const out: [number, number][] = [];
    for (const a of runs) for (let i = a.first; i <= Math.min(a.last, a.first + 20_000); i++) out.push([i, a.size]);
    return out;
  };
  return {
    cols: new AxisSizes(MAX_COLS, l.defaultColWidth, sizes(l.columns)),
    rows: new AxisSizes(MAX_ROWS, l.defaultRowHeight, sizes(l.rows)),
    customRows: new Set(l.rows.filter((r) => r.custom).map((r) => r.first)),
    merged: new MergedCells(l.merged),
    freezeRows: l.frozenRows,
    freezeCols: l.frozenCols,
  };
}

/** The cells on screen, and the block to load around them. */
export function fetchRegion(vp: Viewport, cols: AxisSizes, rows: AxisSizes): { visible: RangeArg; region: RangeArg } {
  // Frozen rows/columns are on screen too, however far the rest is scrolled.
  const visible = rangeToLoad(visibleRange(vp, cols, rows), vp);
  const region = {
    firstRow: Math.max(1, visible.firstRow - FETCH_MARGIN_ROWS),
    lastRow: Math.min(MAX_ROWS, visible.lastRow + FETCH_MARGIN_ROWS),
    firstCol: Math.max(1, visible.firstCol - FETCH_MARGIN_COLS),
    lastCol: Math.min(MAX_COLS, visible.lastCol + FETCH_MARGIN_COLS),
  };
  return { visible, region };
}

/** Layout, filter and the first block of cells of a sheet, at the remembered scroll position. */
export async function loadSheetView(
  sheet: number,
  layoutVersion: number,
  dataVersion: number,
  vp: Viewport,
  seen: { scrollX: number; scrollY: number } | undefined,
): Promise<SheetView> {
  const [l, filter] = await Promise.all([backend.sheetLayout(sheet), backend.autoFilter(sheet)]);
  const parts = layoutParts(l);
  const scrollX = seen?.scrollX ?? 0;
  const scrollY = seen?.scrollY ?? 0;
  const at = { ...vp, scrollX, scrollY, freezeRows: parts.freezeRows, freezeCols: parts.freezeCols };
  const { region } = fetchRegion(at, parts.cols, parts.rows);
  const cache = new CellCache();
  cache.replace(region, await backend.getRange(sheet, region), dataVersion, sheet);
  return { ...parts, filter, cache, layoutKey: `${sheet}:${layoutVersion}`, scrollX, scrollY };
}
