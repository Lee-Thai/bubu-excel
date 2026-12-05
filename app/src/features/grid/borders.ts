// Cell borders drawn like Excel's line styles.
import type { BorderLine, LineStyle } from "../../shared/api/types";

const WIDTH: Record<LineStyle, number> = {
  thin: 1,
  dotted: 1,
  hair: 1,
  dashed: 1,
  dashDot: 1,
  dashDotDot: 1,
  double: 1,
  medium: 2,
  mediumDashed: 2,
  mediumDashDot: 2,
  mediumDashDotDot: 2,
  slantDashDot: 2,
  thick: 3,
};

const DASH: Partial<Record<LineStyle, number[]>> = {
  dotted: [1, 1],
  // Excel shows a hair line as the finest dotted line on screen.
  hair: [1, 1],
  dashed: [3, 1],
  dashDot: [3, 1, 1, 1],
  dashDotDot: [3, 1, 1, 1, 1, 1],
  mediumDashed: [6, 2],
  mediumDashDot: [6, 2, 2, 2],
  mediumDashDotDot: [6, 2, 2, 2, 2, 2],
  slantDashDot: [6, 1, 2, 1],
};

/** Draws one border line along a cell edge. `edge` is the edge's pixel coordinate
 *  (x for vertical lines, y for horizontal ones); the line is centred on the grid line. */
export function drawBorder(
  ctx: CanvasRenderingContext2D,
  line: BorderLine,
  vertical: boolean,
  edge: number,
  from: number,
  to: number,
) {
  const w = WIDTH[line.style];
  ctx.strokeStyle = line.color ?? "#000000";
  ctx.lineWidth = w;
  ctx.setLineDash(DASH[line.style] ?? []);
  const offsets = line.style === "double" ? [-1.5, 0.5] : [w % 2 === 1 ? -0.5 : 0];
  ctx.beginPath();
  for (const o of offsets) {
    const p = Math.round(edge) + o;
    if (vertical) {
      ctx.moveTo(p, from - 1);
      ctx.lineTo(p, to);
    } else {
      ctx.moveTo(from - 1, p);
      ctx.lineTo(to, p);
    }
  }
  ctx.stroke();
  ctx.setLineDash([]);
}
