// Grid controller: holds the scroll position, row/column sizes, cell cache and redraw scheduling.
// Lives outside React so scrolling and drawing do not re-render components.
import { MAX_COLS, MAX_ROWS } from "../../shared/address";
import { backend } from "../../shared/api/backend";
import { useWorkbook } from "../../shared/state/workbook";
import type { Pos } from "../../shared/state/selection";
import type { FilterView, LayoutView, RangeArg } from "../../shared/api/types";
import { CellCache } from "./cellCache";
import { drawGrid, rangeRect, type Viewport } from "./draw";
import { AxisSizes } from "./geometry";
import { MergedCells } from "./merged";
import { CELL_PAD, COL_HEADER_H, ROW_HEADER_W, readTheme, type GridTheme } from "./theme";
import { frozenPx, vpForCell } from "./panes";
import { fetchRegion, isFresh, layoutParts, loadSheetView, sheetKey, type SheetView } from "./sheetViews";
import { Prefetcher } from "./prefetch";
import { useLookupMisses } from "../rules/lookupMisses";

const NO_ROWS = new Set<number>();

function missRowsOf(sheet: number): Set<number> {
  const m = useLookupMisses.getState();
  return m.sheet === sheet ? m.set : NO_ROWS;
}

/** Browsers cap the size of scroll elements, so the scrollbar is scaled when the sheet is too tall. */
const MAX_SCROLL_PX = 10_000_000;

export class GridController {
  vp: Viewport = { width: 0, height: 0, scrollX: 0, scrollY: 0, freezeRows: 0, freezeCols: 0 };
  /** Excel's defaults: 8.43 characters (64px) and 15pt (20px). */
  cols = new AxisSizes(MAX_COLS, 64);
  rows = new AxisSizes(MAX_ROWS, 20);
  /** Rows whose height the user set (they do not grow to fit wrapped text). */
  customRows = new Set<number>();
  /** Range shown while the fill handle is dragged. */
  fillPreview: RangeArg | null = null;
  /** AutoFilter of the sheet (▾ buttons), loaded with the layout. */
  filter: FilterView | null = null;
  merged = new MergedCells();
  cache = new CellCache();
  canvas: HTMLCanvasElement | null = null;
  scroller: HTMLDivElement | null = null;
  spacer: HTMLDivElement | null = null;
  editor: HTMLInputElement | null = null;
  /** Data validation box over the active cell (ValidationCue). */
  cue: HTMLDivElement | null = null;
  private theme: GridTheme | null = null;
  private frame = 0;
  private fetchKey = "";
  /** The layout asked for, and the one `cols`/`rows` currently hold. */
  private layoutKey = "";
  private appliedLayoutKey = "";
  /** Sheet on screen, sheets seen before (shown again without waiting) and the one loading. */
  private shown: string | null = null;
  private views = new Map<string, SheetView>();
  private loading = "";
  private pendingReveal = false;
  readonly prefetcher: Prefetcher;

  constructor() {
    const grid = this;
    this.prefetcher = new Prefetcher({
      views: this.views,
      get vp() {
        return grid.vp;
      },
      isShowing: (key) => grid.shown === key,
    });
  }

  get scaleX() {
    return Math.max(1, (ROW_HEADER_W + this.cols.total()) / MAX_SCROLL_PX);
  }
  get scaleY() {
    return Math.max(1, (COL_HEADER_H + this.rows.total()) / MAX_SCROLL_PX);
  }

  /** Updates the scroll element's size from the total row and column sizes. */
  updateSpacer() {
    if (!this.spacer) return;
    this.spacer.style.width = `${(ROW_HEADER_W + this.cols.total()) / this.scaleX}px`;
    this.spacer.style.height = `${(COL_HEADER_H + this.rows.total()) / this.scaleY}px`;
  }

  /** Device pixel ratio the canvas backing store was last sized for. */
  private dpr = 1;

  resize(width: number, height: number) {
    this.vp.width = width;
    this.vp.height = height;
    const c = this.canvas;
    if (c) {
      const dpr = (this.dpr = window.devicePixelRatio || 1);
      c.width = Math.round(width * dpr);
      c.height = Math.round(height * dpr);
      c.style.width = `${width}px`;
      c.style.height = `${height}px`;
    }
    this.theme = null;
    this.setScroll(this.vp.scrollX, this.vp.scrollY);
  }

  setScroll(x: number, y: number) {
    const maxX = Math.max(0, ROW_HEADER_W + this.cols.total() - this.vp.width);
    const maxY = Math.max(0, COL_HEADER_H + this.rows.total() - this.vp.height);
    this.vp.scrollX = Math.min(Math.max(0, x), maxX);
    this.vp.scrollY = Math.min(Math.max(0, y), maxY);
    if (this.scroller) {
      this.scroller.scrollLeft = this.vp.scrollX / this.scaleX;
      this.scroller.scrollTop = this.vp.scrollY / this.scaleY;
    }
    this.requestDraw();
  }

  /** Scroll event of the scrollbar. If the position matches the current one (set by setScroll itself)
   *  ignore it; if it is more than 1px off, the user dragged the scrollbar. */
  onNativeScroll() {
    const s = this.scroller;
    if (!s) return;
    let changed = false;
    if (Math.abs(s.scrollLeft - this.vp.scrollX / this.scaleX) > 1) {
      this.vp.scrollX = s.scrollLeft * this.scaleX;
      changed = true;
    }
    if (Math.abs(s.scrollTop - this.vp.scrollY / this.scaleY) > 1) {
      this.vp.scrollY = s.scrollTop * this.scaleY;
      changed = true;
    }
    if (changed) this.requestDraw();
  }

  pageRows(): number {
    return Math.max(1, Math.floor((this.vp.height - COL_HEADER_H) / this.rows.defaultSize) - 1);
  }

  /** Scrolls so the cell is fully visible. */
  ensureVisible(p: Pos) {
    let { scrollX: x, scrollY: y } = this.vp;
    // Frozen rows/columns are always visible; the others scroll in the space after them.
    const f = frozenPx(this.vp, this.cols, this.rows);
    const viewW = this.vp.width - ROW_HEADER_W - f.w;
    const viewH = this.vp.height - COL_HEADER_H - f.h;
    const top = this.rows.start(p.row) - f.h;
    const bottom = this.rows.end(p.row) - f.h;
    if (p.row > this.vp.freezeRows) {
      if (top < y) y = top;
      else if (bottom > y + viewH) y = bottom - viewH;
    }
    const left = this.cols.start(p.col) - f.w;
    const right = this.cols.end(p.col) - f.w;
    if (p.col > this.vp.freezeCols) {
      if (left < x) x = left;
      else if (right > x + viewW) x = Math.min(left, right - viewW);
    }
    if (x !== this.vp.scrollX || y !== this.vp.scrollY) this.setScroll(x, y);
  }

  /** Scrolls to the active cell, waiting for its sheet to be on screen. */
  reveal() {
    const st = useWorkbook.getState();
    if (this.shown !== null && sheetKey(st) !== this.shown) this.pendingReveal = true;
    else this.ensureVisible(st.selection.active);
  }

  /**
   * Switches to the store's sheet. False while it loads: the canvas keeps the previous
   * frame, so a half-loaded sheet (old cells, wrong column widths) is never drawn.
   */
  private syncSheet(): boolean {
    const st = useWorkbook.getState();
    const key = sheetKey(st);
    if (this.shown === null || key === null || key === this.shown) {
      this.shown = key;
      this.loading = "";
      return true;
    }
    const layoutKey = `${st.sheet}:${st.layoutVersion}`;
    const seen = this.views.get(key);
    if (isFresh(seen, st.sheet, st.layoutVersion, st.dataVersion)) {
      this.show(key, seen!);
      return true;
    }
    const tag = `${key}:${layoutKey}:${st.dataVersion}`;
    if (tag === this.loading) return false;
    this.loading = tag;
    loadSheetView(st.sheet, st.layoutVersion, st.dataVersion, this.vp, seen)
      .then((view) => {
        if (this.loading !== tag) return;
        this.show(key, view);
        this.requestDraw();
      })
      .catch((e) => {
        if (this.loading !== tag) return;
        // Show the sheet anyway; the normal loading path takes over.
        this.loading = "";
        this.shown = key;
        useWorkbook.getState().reportError(e);
      });
    return false;
  }

  private show(key: string, view: SheetView) {
    const previous = this.shown!;
    // Another file: nothing remembered applies to it.
    if (previous.split(":")[0] !== key.split(":")[0]) this.views.clear();
    else {
      const { cols, rows, customRows, merged, filter, cache } = this;
      const { scrollX, scrollY, freezeRows, freezeCols } = this.vp;
      const layoutKey = this.appliedLayoutKey;
      this.views.set(previous, { cols, rows, customRows, merged, filter, cache, layoutKey, scrollX, scrollY, freezeRows, freezeCols });
    }
    this.shown = key;
    this.loading = "";
    this.prefetcher.schedule();
    this.fetchKey = "";
    this.layoutKey = this.appliedLayoutKey = view.layoutKey;
    this.fillPreview = null;
    this.filter = view.filter;
    this.cache = view.cache;
    this.useLayout(view);
    this.setScroll(view.scrollX, view.scrollY);
    if (this.pendingReveal) {
      this.pendingReveal = false;
      this.ensureVisible(useWorkbook.getState().selection.active);
    }
  }

  requestDraw() {
    if (this.frame) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = 0;
      this.draw();
    });
  }

  private draw() {
    const ctx = this.canvas?.getContext("2d");
    if (!ctx || this.vp.width === 0 || !this.syncSheet()) return;
    this.theme ??= readTheme();
    // Use the ratio the backing store was sized with; a display change re-sizes it (Grid.tsx).
    ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    const st = useWorkbook.getState();
    drawGrid({
      ctx,
      vp: this.vp,
      cols: this.cols,
      rows: this.rows,
      cache: this.cache,
      merged: this.merged,
      sel: st.selection,
      editing: st.editing,
      copied: st.copied && st.copied.sheet === st.sheet ? st.copied.range : null,
      fillPreview: this.fillPreview,
      filter: this.filter,
      missRows: missRowsOf(st.sheet),
      theme: this.theme,
    });
    this.positionEditor(ctx);
    this.ensureLayout(st.sheet, st.layoutVersion);
    this.ensureData(st.sheet, st.dataVersion);
  }

  /** Column widths, row heights and merged cells of the sheet, from Rust. */
  applyLayout(l: LayoutView) {
    this.useLayout(layoutParts(l));
    this.setScroll(this.vp.scrollX, this.vp.scrollY);
  }

  private useLayout(l: ReturnType<typeof layoutParts>) {
    this.cols = l.cols;
    this.rows = l.rows;
    this.customRows = l.customRows;
    this.merged = l.merged;
    this.vp.freezeRows = l.freezeRows;
    this.vp.freezeCols = l.freezeCols;
    this.updateSpacer();
  }

  private ensureLayout(sheet: number, version: number) {
    const key = `${sheet}:${version}`;
    if (key === this.layoutKey) return;
    this.layoutKey = key;
    Promise.all([backend.sheetLayout(sheet), backend.autoFilter(sheet)])
      .then(([l, f]) => {
        if (this.layoutKey !== key) return;
        this.filter = f;
        this.appliedLayoutKey = key;
        this.applyLayout(l);
      })
      .catch((e) => useWorkbook.getState().reportError(e));
  }

  /** Places the input over the active (or edited) cell, widening it to fit the text while editing. */
  private positionEditor(ctx: CanvasRenderingContext2D) {
    const el = this.editor;
    if (!el) return;
    const st = useWorkbook.getState();
    const p = st.editing ?? st.selection.active;
    const area = this.merged.at(p.row, p.col) ?? { firstRow: p.row, lastRow: p.row, firstCol: p.col, lastCol: p.col };
    const r = rangeRect(area, vpForCell(this.vp, area.firstRow, area.firstCol), this.cols, this.rows);
    let w = r.w;
    if (st.editing) {
      const textW = ctx.measureText(st.editing.text).width + CELL_PAD * 2 + 6;
      w = Math.min(Math.max(r.w, textW), Math.max(r.w, this.vp.width - r.x));
    }
    el.style.left = `${Math.max(r.x, ROW_HEADER_W - r.w)}px`;
    el.style.top = `${Math.max(r.y, COL_HEADER_H - r.h)}px`;
    el.style.width = `${w}px`;
    el.style.height = `${r.h}px`;
    const cue = this.cue;
    if (cue) {
      // Hidden when the cell is scrolled under the headers.
      const shown = r.x + r.w > ROW_HEADER_W && r.y + r.h > COL_HEADER_H;
      cue.style.display = shown ? "" : "none";
      cue.style.left = `${r.x}px`;
      cue.style.top = `${r.y}px`;
      cue.style.width = `${r.w}px`;
      cue.style.height = `${r.h}px`;
    }
  }

  /** Loads the cells around the visible area if the cache does not have them. */
  private ensureData(sheet: number, version: number) {
    const { visible, region } = fetchRegion(this.vp, this.cols, this.rows);
    if (this.cache.covers(visible, version, sheet)) return;
    const key = `${sheet}:${version}:${region.firstRow}:${region.lastRow}:${region.firstCol}:${region.lastCol}`;
    if (key === this.fetchKey) return;
    this.fetchKey = key;
    backend
      .getRange(sheet, region)
      .then((data) => {
        if (this.fetchKey !== key) return;
        this.cache.replace(region, data, version, sheet);
        this.fetchKey = "";
        this.requestDraw();
      })
      .catch((e) => {
        this.fetchKey = "";
        useWorkbook.getState().reportError(e);
      });
  }
}
