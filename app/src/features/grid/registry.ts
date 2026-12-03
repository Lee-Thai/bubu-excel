// The grid controller of the app, so menu/toolbar actions can reach merged cells and sizes.
import type { GridController } from "./controller";

let ctl: GridController | null = null;

export function registerGridController(c: GridController | null) {
  ctl = c;
}

export function gridController(): GridController | null {
  return ctl;
}
