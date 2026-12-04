// Spreadsheet grid: a canvas draws, a scroll layer on top takes the mouse, a hidden input takes keys.
import { useEffect, useMemo, useRef } from "react";
import { registerGridFocus } from "../../shared/state/focus";
import { useWorkbook } from "../../shared/state/workbook";
import { CellEditor } from "./CellEditor";
import { ValidationCue } from "../validation/ValidationCue";
import { GridController } from "./controller";
import { attachMouse } from "./mouse";
import { registerGridController } from "./registry";
import { useLookupMisses } from "../rules/lookupMisses";
import "./Grid.css";

export function Grid() {
  const ctl = useMemo(() => new GridController(), []);
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const wrap = wrapRef.current!;
    const focusEditor = () => ctl.editor?.focus({ preventScroll: true });
    registerGridFocus(focusEditor);
    registerGridController(ctl);
    ctl.updateSpacer();
    const ro = new ResizeObserver(() => ctl.resize(wrap.clientWidth, wrap.clientHeight));
    ro.observe(wrap);
    // Moving the window to a display with another pixel ratio does not resize it: watch the ratio too.
    let dprQuery: MediaQueryList | null = null;
    const onDpr = () => {
      ctl.resize(wrap.clientWidth, wrap.clientHeight);
      watchDpr();
    };
    const watchDpr = () => {
      dprQuery?.removeEventListener("change", onDpr);
      dprQuery = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      dprQuery.addEventListener("change", onDpr);
    };
    watchDpr();
    const detach = attachMouse(ctl, focusEditor);
    const unsub = useWorkbook.subscribe((st, prev) => {
      if (st.revealVersion !== prev.revealVersion) ctl.reveal();
      ctl.requestDraw();
      ctl.prefetcher.schedule();
    });
    const unsubMisses = useLookupMisses.subscribe(() => ctl.requestDraw());
    ctl.prefetcher.schedule();
    // Redraw once the Inter font has loaded so text does not switch fonts midway.
    void document.fonts?.ready.then(() => ctl.requestDraw());
    focusEditor();
    // Dev only: window.bubuDebugFill(100000) fills fake data to test scrolling.
    if (import.meta.env.DEV) {
      (window as unknown as Record<string, unknown>).bubuDebugFill = async (rows: number) => {
        const { backend } = await import("../../shared/api/backend");
        await backend.debugFillRows(useWorkbook.getState().sheet, rows);
        useWorkbook.getState().dataChanged();
      };
      (window as unknown as Record<string, unknown>).bubuGrid = ctl;
      // VITE_BUBU_FILL_ROWS=100000 npm run tauri dev: fills fake data at startup to test scrolling.
      const fill = Number(import.meta.env.VITE_BUBU_FILL_ROWS ?? 0);
      if (fill > 0) void (window as unknown as { bubuDebugFill: (n: number) => Promise<void> }).bubuDebugFill(fill);
    }
    return () => {
      ro.disconnect();
      dprQuery?.removeEventListener("change", onDpr);
      registerGridController(null);
      detach();
      unsub();
      unsubMisses();
      ctl.prefetcher.stop();
    };
  }, [ctl]);

  return (
    <div className="grid" ref={wrapRef}>
      <canvas ref={(el) => void (ctl.canvas = el)} className="grid-canvas" />
      <div className="grid-scroller" ref={(el) => void (ctl.scroller = el)} onScroll={() => ctl.onNativeScroll()}>
        <div ref={(el) => void (ctl.spacer = el)} />
      </div>
      <CellEditor ctl={ctl} />
      <ValidationCue ctl={ctl} />
    </div>
  );
}
