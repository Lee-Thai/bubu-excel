// Draws the cell layer: grid lines, merged areas, fills, borders and text with
// each cell's font, colour and alignment, the way Excel lays them out.
import type { RangeArg } from "../../shared/api/types";
import type { CachedCell } from "./cellCache";
import { drawBorder } from "./borders";
import type { DrawInput, VisibleRange } from "./draw";
import { cellRect } from "./draw";
import { fitNumber, fitsExcel, lineHeight, ptToPx, wrapLines, EXCEL_PAD } from "./textFit";
import { COL_HEADER_H, ROW_HEADER_W, type GridTheme } from "./theme";
import { filterReserve } from "./filterButtons";

const FILL_MARK = "\u0001";
/** Space between the cell edge and its text (px). */
export const TEXT_PAD = 3;
/** How far text may overflow into empty neighbours, in columns. */
const OVERFLOW_COLS = 20;

interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export function cellFont(cell: CachedCell, theme: GridTheme): { font: string; px: number } {
  const s = cell.s;
  const px = ptToPx(s.fontSize > 0 ? s.fontSize : 11);
  const family = s.fontName ? `"${s.fontName}", ${theme.fontFamily}` : theme.fontFamily;
  return { font: `${s.italic ? "italic " : ""}${s.bold ? 700 : 400} ${px}px ${family}`, px };
}

function areaRect(d: DrawInput, r: RangeArg): Rect {
  const a = cellRect(r.firstRow, r.firstCol, d.vp, d.cols, d.rows);
  const b = cellRect(r.lastRow, r.lastCol, d.vp, d.cols, d.rows);
  return { x: a.x, y: a.y, w: b.x + b.w - a.x, h: b.y + b.h - a.y };
}

/** The rectangle a cell draws into: the whole merged area for a merge's top-left cell,
 *  null for the other cells of a merge. */
function drawRect(d: DrawInput, row: number, col: number): Rect | null {
  const m = d.merged.at(row, col);
  if (!m) return cellRect(row, col, d.vp, d.cols, d.rows);
  if (m.firstRow !== row || m.firstCol !== col) return null;
  return areaRect(d, m);
}

function drawGridLines(d: DrawInput, v: VisibleRange) {
  const { ctx, vp, cols, rows, theme } = d;
  ctx.strokeStyle = theme.gridLine;
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    if (rows.size(r) === 0) continue;
    const y = Math.round(COL_HEADER_H + rows.end(r) - vp.scrollY) - 0.5;
    ctx.moveTo(ROW_HEADER_W, y);
    ctx.lineTo(vp.width, y);
  }
  for (let c = v.firstCol; c <= v.lastCol; c++) {
    if (cols.size(c) === 0) continue;
    const x = Math.round(ROW_HEADER_W + cols.end(c) - vp.scrollX) - 0.5;
    ctx.moveTo(x, COL_HEADER_H);
    ctx.lineTo(x, vp.height);
  }
  ctx.stroke();
}

/** Merged areas hide the grid lines inside them; filled cells hide their own grid lines. */
function drawBackgrounds(d: DrawInput, v: VisibleRange, merges: RangeArg[]) {
  const { ctx, cache, theme } = d;
  for (const m of merges) {
    const rect = areaRect(d, m);
    const fill = cache.get(m.firstRow, m.firstCol)?.s.fill;
    ctx.fillStyle = fill ?? theme.surface;
    if (fill) ctx.fillRect(rect.x, rect.y, rect.w, rect.h);
    else ctx.fillRect(rect.x, rect.y, rect.w - 1, rect.h - 1);
  }
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    for (let c = v.firstCol; c <= v.lastCol; c++) {
      const cell = cache.get(r, c);
      if (!cell?.s.fill || d.merged.at(r, c)) continue;
      const rect = cellRect(r, c, d.vp, d.cols, d.rows);
      ctx.fillStyle = cell.s.fill;
      ctx.fillRect(rect.x, rect.y, rect.w, rect.h);
    }
  }
}

/** Data bars of conditional formatting: from the zero axis to the value, with a 2px margin. */
function drawDataBars(d: DrawInput, v: VisibleRange) {
  const { ctx, cache } = d;
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    for (let c = v.firstCol; c <= v.lastCol; c++) {
      const bar = cache.get(r, c)?.bar;
      if (!bar) continue;
      const rect = cellRect(r, c, d.vp, d.cols, d.rows);
      const inner = rect.w - 4;
      if (inner <= 0 || rect.h <= 4) continue;
      const from = rect.x + 2 + inner * Math.min(bar.axis, bar.value);
      const to = rect.x + 2 + inner * Math.max(bar.axis, bar.value);
      if (to - from < 0.5) continue;
      const color = bar.value < bar.axis ? bar.negativeColor : bar.color;
      if (bar.gradient) {
        const g = ctx.createLinearGradient(from, 0, to, 0);
        g.addColorStop(0, color);
        g.addColorStop(1, d.theme.surface);
        ctx.fillStyle = g;
      } else {
        ctx.fillStyle = color;
      }
      ctx.fillRect(from, rect.y + 2, to - from, rect.h - 5);
      ctx.strokeStyle = color;
      ctx.lineWidth = 1;
      ctx.strokeRect(Math.round(from) + 0.5, rect.y + 2.5, Math.max(0, Math.round(to - from) - 1), rect.h - 6);
    }
  }
}

/** Tint over the rows whose lookup key was not found (multiplied, so fills show through). */
function drawMissRows(d: DrawInput, v: VisibleRange) {
  if (d.missRows.size === 0) return;
  const { ctx, vp, cols, rows, theme } = d;
  ctx.save();
  ctx.globalCompositeOperation = "multiply";
  ctx.fillStyle = theme.warnBg;
  const x = ROW_HEADER_W + cols.start(v.firstCol) - vp.scrollX;
  const right = ROW_HEADER_W + cols.end(v.lastCol) - vp.scrollX;
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    if (!d.missRows.has(r) || rows.size(r) === 0) continue;
    ctx.fillRect(x, COL_HEADER_H + rows.start(r) - vp.scrollY, right - x, rows.size(r));
  }
  ctx.restore();
}

function drawCellBorders(d: DrawInput, v: VisibleRange) {
  const { ctx, cache } = d;
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    for (let c = v.firstCol; c <= v.lastCol; c++) {
      const b = cache.get(r, c)?.s.borders;
      if (!b || !(b.left || b.right || b.top || b.bottom)) continue;
      const rect = cellRect(r, c, d.vp, d.cols, d.rows);
      if (rect.w === 0 || rect.h === 0) continue;
      const right = rect.x + rect.w;
      const bottom = rect.y + rect.h;
      if (b.top) drawBorder(ctx, b.top, false, rect.y, rect.x, right);
      if (b.bottom) drawBorder(ctx, b.bottom, false, bottom, rect.x, right);
      if (b.left) drawBorder(ctx, b.left, true, rect.x, rect.y, bottom);
      if (b.right) drawBorder(ctx, b.right, true, right, rect.y, bottom);
    }
  }
}

type Align = "left" | "center" | "right";

function horizontal(cell: CachedCell): Align {
  switch (cell.s.hAlign) {
    case "left":
    case "fill":
    case "justify":
      return "left";
    case "center":
    case "centerContinuous":
    case "distributed":
      return "center";
    case "right":
      return "right";
    default:
      return cell.kind === "number" ? "right" : cell.kind === "text" ? "left" : "center";
  }
}

/** How far non-wrapped text may spill into empty neighbours: [left px, right px]. */
function overflow(d: DrawInput, row: number, col: number, align: Align, need: number, w: number): [number, number] {
  if (need <= w) return [0, 0];
  const free = (c: number) => !d.cache.hasValue(row, c) && !d.merged.at(row, c);
  let left = 0;
  let right = 0;
  const grow = (dir: 1 | -1, limit: number) => {
    let total = 0;
    for (let c = col + dir, n = 0; c >= 1 && n < OVERFLOW_COLS && total < limit && free(c); c += dir, n++) {
      total += d.cols.size(c);
    }
    return total;
  };
  if (align === "left") right = grow(1, need - w);
  else if (align === "right") left = grow(-1, need - w);
  else {
    const half = (need - w) / 2;
    left = grow(-1, half);
    right = grow(1, half);
  }
  return [left, right];
}

function decorate(ctx: CanvasRenderingContext2D, cell: CachedCell, x: number, base: number, width: number, px: number) {
  if (!cell.s.underline && !cell.s.strike) return;
  ctx.fillStyle = ctx.strokeStyle = ctx.fillStyle;
  const t = Math.max(1, Math.round(px / 14));
  if (cell.s.underline) ctx.fillRect(x, Math.round(base + px * 0.12), width, t);
  if (cell.s.strike) ctx.fillRect(x, Math.round(base - px * 0.3), width, t);
}

function drawText(d: DrawInput, row: number, col: number, cell: CachedCell, full: Rect) {
  const { ctx, theme } = d;
  // Whether a number fits (or shows ####) is decided on the whole cell, like Excel;
  // it is then drawn left of the filter's ▾ button, squeezed if needed, so no digit is hidden.
  const lastCol = d.merged.at(row, col)?.lastCol ?? col;
  const reserve = filterReserve(d.filter, row, lastCol, full.w, full.h);
  const rect = { ...full, w: Math.max(1, full.w - reserve) };
  const { font, px } = cellFont(cell, theme);
  ctx.font = font;
  ctx.fillStyle = cell.color ?? cell.s.color ?? theme.text;
  ctx.textBaseline = "alphabetic";
  const align = horizontal(cell);
  const descent = Math.round(px * 0.3);
  const inner = rect.w - TEXT_PAD * 2;
  const wrap = cell.s.wrap && cell.kind === "text";
  let lines = [cell.text];
  if (wrap) lines = wrapLines(cell.text, inner, (s) => ctx.measureText(s).width);
  else if (cell.kind === "text" && cell.text.includes("\n")) lines = [cell.text.replace(/\n/g, " ")];

  // Vertical position of the first baseline.
  const lh = lineHeight(px);
  const block = lines.length * lh;
  const top =
    cell.s.vAlign === "top"
      ? rect.y
      : cell.s.vAlign === "center"
        ? rect.y + (rect.h - block) / 2
        : rect.y + rect.h - block;
  const baseline = (i: number) => Math.round(top + (i + 1) * lh - descent);

  let clip = { x: rect.x + 1, w: rect.w - 2 };
  if (cell.kind === "number") {
    const general = /^general$/i.test(cell.s.numFmt);
    const plain = cell.text.split(FILL_MARK).join("");
    const shown = fitNumber(plain, general, px, full.w);
    if (shown !== plain || !cell.text.includes(FILL_MARK)) {
      lines = [shown];
    } else {
      // Accounting format: left part at the left edge, the rest at the right edge.
      const [left, right] = cell.text.split(FILL_MARK);
      ctx.save();
      ctx.beginPath();
      ctx.rect(clip.x, rect.y, clip.w, rect.h);
      ctx.clip();
      ctx.textAlign = "left";
      ctx.fillText(left, rect.x + TEXT_PAD, baseline(0));
      ctx.textAlign = "right";
      ctx.fillText(right, rect.x + rect.w - TEXT_PAD, baseline(0));
      ctx.restore();
      return;
    }
  } else if (!wrap) {
    const need = ctx.measureText(lines[0]).width + TEXT_PAD * 2;
    const [l, r] = overflow(d, row, col, align, need, rect.w);
    clip = { x: rect.x - l + 1, w: rect.w + l + r - 2 };
  }

  ctx.save();
  ctx.beginPath();
  ctx.rect(clip.x, rect.y, clip.w, rect.h);
  ctx.clip();
  ctx.textAlign = align;
  const x = align === "left" ? rect.x + TEXT_PAD : align === "right" ? rect.x + rect.w - TEXT_PAD : rect.x + rect.w / 2;
  lines.forEach((line, i) => {
    const width = ctx.measureText(line).width;
    // Excel fits numbers with Calibri's widths; squeeze if the grid font is wider.
    const avail = Math.max(1, rect.w - EXCEL_PAD);
    if (cell.kind === "number" && width > avail && fitsExcel(line, px, full.w)) {
      ctx.save();
      ctx.translate(x, 0);
      ctx.scale(avail / width, 1);
      ctx.fillText(line, 0, baseline(i));
      ctx.restore();
    } else {
      ctx.fillText(line, x, baseline(i));
    }
    const start = align === "left" ? x : align === "right" ? x - width : x - width / 2;
    decorate(ctx, cell, start, baseline(i), Math.min(width, clip.w), px);
  });
  ctx.restore();
}

export function drawCellLayer(d: DrawInput, v: VisibleRange) {
  const merges = d.merged.overlapping(v);
  drawGridLines(d, v);
  drawBackgrounds(d, v, merges);
  drawMissRows(d, v);
  drawDataBars(d, v);
  drawCellBorders(d, v);
  // Text: also from cells left of the view, whose text may overflow into it.
  const firstCol = Math.max(1, v.firstCol - OVERFLOW_COLS);
  const drawn = new Set<string>();
  const one = (r: number, c: number) => {
    const cell = d.cache.get(r, c);
    if (!cell || cell.kind === "empty" || !cell.text || cell.bar?.showValue === false) return;
    if (d.editing && d.editing.row === r && d.editing.col === c) return;
    const rect = drawRect(d, r, c);
    if (!rect || rect.w <= 0 || rect.h <= 0) return;
    drawText(d, r, c, cell, rect);
  };
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    for (let c = firstCol; c <= v.lastCol + OVERFLOW_COLS; c++) one(r, c);
  }
  // Merges whose top-left cell is scrolled out of view.
  for (const m of merges) {
    const key = `${m.firstRow}:${m.firstCol}`;
    if (drawn.has(key)) continue;
    drawn.add(key);
    if (m.firstRow < v.firstRow || m.firstCol < firstCol) one(m.firstRow, m.firstCol);
  }
}
