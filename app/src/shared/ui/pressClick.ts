// Reliable clicks for bars that keep the grid focused (toolbar, menu, status bar).
//
// Those bars cancel "mousedown" so the grid keeps keyboard focus. In the macOS webview
// (WKWebView) the "click" that should follow is then sometimes lost, so a button needed a
// second click. Here a press counts when the mouse goes down and up on the same button:
// we fire click() ourselves on mouseup and drop the native click if it still arrives.
import type { MouseEvent as ReactMouseEvent } from "react";

/** Elements that act on click inside such a bar. */
const PRESSABLE = "button, [data-press]";

let pressed: Element | null = null;
let synthetic: { el: Element; until: number } | null = null;

function target(e: ReactMouseEvent): Element | null {
  return e.target instanceof Element ? e.target.closest(PRESSABLE) : null;
}

/** Handlers to spread on a bar. Keeps focus where it is, like `preventDefault` on mousedown did. */
export const pressClick = {
  onMouseDown(e: ReactMouseEvent) {
    // Dropdown lists need the default action to open.
    if (e.target instanceof HTMLSelectElement) return;
    e.preventDefault();
    pressed = e.button === 0 ? target(e) : null;
  },
  onMouseUp(e: ReactMouseEvent) {
    const el = target(e);
    const hit = e.button === 0 && el !== null && el === pressed;
    pressed = null;
    if (!hit || !(el instanceof HTMLElement)) return;
    synthetic = { el, until: performance.now() + 400 };
    el.click();
  },
  onClickCapture(e: ReactMouseEvent) {
    // The native click that follows our own: already handled.
    if (e.nativeEvent.isTrusted && synthetic && target(e) === synthetic.el && performance.now() < synthetic.until) {
      e.stopPropagation();
      e.preventDefault();
      synthetic = null;
    }
  },
};
