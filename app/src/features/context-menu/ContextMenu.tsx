// Right-click menu. Opened with `openContextMenu(x, y, entries)`; closes on a click outside or Esc.
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { create } from "zustand";
import type { MenuEntry } from "../../shared/ui/menu";
import { pressClick } from "../../shared/ui/pressClick";
import "../../shared/ui/menu.css";
import "./ContextMenu.css";

interface MenuState {
  open: { x: number; y: number; entries: MenuEntry[] } | null;
}

const useContextMenu = create<MenuState>(() => ({ open: null }));

export function openContextMenu(x: number, y: number, entries: MenuEntry[]) {
  useContextMenu.setState({ open: { x, y, entries } });
}

function close() {
  useContextMenu.setState({ open: null });
}

export function ContextMenu() {
  const open = useContextMenu((s) => s.open);
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState({ x: 0, y: 0 });

  // Keep the menu inside the window.
  useLayoutEffect(() => {
    if (!open || !ref.current) return;
    const r = ref.current.getBoundingClientRect();
    setPos({
      x: Math.max(4, Math.min(open.x, window.innerWidth - r.width - 4)),
      y: Math.max(4, Math.min(open.y, window.innerHeight - r.height - 4)),
    });
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const outside = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) close();
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        close();
      }
    };
    window.addEventListener("mousedown", outside, true);
    window.addEventListener("keydown", esc, true);
    window.addEventListener("blur", close);
    return () => {
      window.removeEventListener("mousedown", outside, true);
      window.removeEventListener("keydown", esc, true);
      window.removeEventListener("blur", close);
    };
  }, [open]);

  if (!open) return null;
  return (
    <div
      ref={ref}
      className="menu-dropdown context-menu"
      role="menu"
      style={{ left: pos.x, top: pos.y }}
      onContextMenu={(e) => e.preventDefault()}
      {...pressClick}
    >
      {open.entries.map((e) => (
        <button
          key={e.label}
          type="button"
          role="menuitem"
          className={e.separator ? "menu-entry menu-sep" : "menu-entry"}
          tabIndex={-1}
          onClick={() => {
            close();
            e.run();
          }}
        >
          <span>{e.label}</span>
          {e.shortcut && <span className="menu-shortcut">{e.shortcut}</span>}
        </button>
      ))}
    </div>
  );
}
