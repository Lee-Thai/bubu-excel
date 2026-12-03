// A menu entry (menu bar and right-click menus).
import { isMac } from "../platform";

export interface MenuEntry {
  label: string;
  shortcut?: string;
  run(): void;
  /** Draws a line above the entry. */
  separator?: boolean;
}

/** Shortcut text for the platform: ⌘X on Mac, Ctrl+X elsewhere. */
export const shortcut = (k: string, shift = false) =>
  isMac ? `${shift ? "⇧" : ""}⌘${k}` : `Ctrl+${shift ? "Shift+" : ""}${k}`;
