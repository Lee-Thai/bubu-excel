// Whether the Format Cells dialog is open.
import { create } from "zustand";

export const useFormatDialog = create<{ open: boolean; show(): void; hide(): void }>((set) => ({
  open: false,
  show: () => {
    // Take focus from the grid so typing does not start editing a cell.
    (document.activeElement as HTMLElement | null)?.blur();
    set({ open: true });
  },
  hide: () => set({ open: false }),
}));
