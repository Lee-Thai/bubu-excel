// Lưới bảng tính: canvas vẽ, lớp cuộn phía trên nhận chuột, ô input ẩn nhận phím.
import { useEffect, useMemo, useRef } from "react";
import { registerGridFocus } from "../../shared/state/focus";
import { useWorkbook } from "../../shared/state/workbook";
import { CellEditor } from "./CellEditor";
import { GridController } from "./controller";
import { attachMouse } from "./mouse";
import "./Grid.css";

export function Grid() {
  const ctl = useMemo(() => new GridController(), []);
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const wrap = wrapRef.current!;
    const focusEditor = () => ctl.editor?.focus({ preventScroll: true });
    registerGridFocus(focusEditor);
    ctl.updateSpacer();
    const ro = new ResizeObserver(() => ctl.resize(wrap.clientWidth, wrap.clientHeight));
    ro.observe(wrap);
    const detach = attachMouse(ctl, focusEditor);
    const unsub = useWorkbook.subscribe((st, prev) => {
      if (st.revealVersion !== prev.revealVersion) ctl.ensureVisible(st.selection.active);
      ctl.requestDraw();
    });
    // Vẽ lại khi font Inter tải xong để chữ không bị đổi font giữa chừng.
    void document.fonts?.ready.then(() => ctl.requestDraw());
    focusEditor();
    // Chỉ bản dev: window.bubuDebugFill(100000) điền dữ liệu giả để thử cuộn.
    if (import.meta.env.DEV) {
      (window as unknown as Record<string, unknown>).bubuDebugFill = async (rows: number) => {
        const { backend } = await import("../../shared/api/backend");
        await backend.debugFillRows(useWorkbook.getState().sheet, rows);
        useWorkbook.getState().dataChanged();
      };
      (window as unknown as Record<string, unknown>).bubuGrid = ctl;
      // VITE_BUBU_FILL_ROWS=100000 npm run tauri dev: tự điền dữ liệu giả khi mở app để thử cuộn.
      const fill = Number(import.meta.env.VITE_BUBU_FILL_ROWS ?? 0);
      if (fill > 0) void (window as unknown as { bubuDebugFill: (n: number) => Promise<void> }).bubuDebugFill(fill);
    }
    return () => {
      ro.disconnect();
      detach();
      unsub();
    };
  }, [ctl]);

  return (
    <div className="grid" ref={wrapRef}>
      <canvas ref={(el) => void (ctl.canvas = el)} className="grid-canvas" />
      <div className="grid-scroller" ref={(el) => void (ctl.scroller = el)} onScroll={() => ctl.onNativeScroll()}>
        <div ref={(el) => void (ctl.spacer = el)} />
      </div>
      <CellEditor ctl={ctl} />
    </div>
  );
}
