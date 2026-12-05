// What data validation shows on the active cell: the ▾ button of a list (and the
// list it opens) and the input message. The grid controller places the box over
// the active cell on every frame (controller.ts positionCue).
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { ListItem, Validation } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import type { GridController } from "../grid/controller";
import "./ValidationCue.css";

interface Rule {
  key: string;
  rule: Validation | null;
  items: ListItem[] | null;
}

/** Writes a picked item into the cell like typing it, so validation and undo apply. */
async function pick(row: number, col: number, item: ListItem) {
  const st = useWorkbook.getState();
  useWorkbook.setState({ editing: { row, col, text: item.input, source: "type" } });
  await st.commitEdit(null);
}

export function ValidationCue({ ctl }: { ctl: GridController }) {
  const sheet = useWorkbook((s) => s.sheet);
  const book = useWorkbook((s) => s.book);
  const active = useWorkbook((s) => s.selection.active);
  const version = useWorkbook((s) => s.dataVersion);
  const editing = useWorkbook((s) => s.editing !== null);
  const [cue, setCue] = useState<Rule>({ key: "", rule: null, items: null });
  const [open, setOpen] = useState(false);
  const key = `${book}:${sheet}:${active.row}:${active.col}:${version}`;

  useEffect(() => {
    setOpen(false);
    let live = true;
    const { row, col } = active;
    const t = window.setTimeout(() => {
      Promise.all([backend.validationAt(sheet, row, col), backend.validationList(sheet, row, col)])
        .then(([rule, items]) => live && setCue({ key, rule, items }))
        .catch(() => live && setCue({ key, rule: null, items: null }));
    }, 60);
    return () => {
      live = false;
      window.clearTimeout(t);
    };
    // `key` covers sheet, cell and data.
  }, [key]);

  useEffect(() => {
    if (!open) return;
    const esc = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      setOpen(false);
    };
    const outside = (e: MouseEvent) => {
      // Presses outside the window (seen at -1,-1 when another app takes focus) do not close it.
      if (e.clientX < 0 || e.clientY < 0 || (e.target as Element).closest?.(".vc")) return;
      setOpen(false);
    };
    window.addEventListener("keydown", esc, true);
    window.addEventListener("mousedown", outside, true);
    return () => {
      window.removeEventListener("keydown", esc, true);
      window.removeEventListener("mousedown", outside, true);
    };
  }, [open]);

  const fresh = cue.key === key;
  const rule = fresh ? cue.rule : null;
  const items = fresh ? cue.items : null;
  const prompt = rule?.showInput && (rule.promptTitle || rule.prompt) ? rule : null;

  return (
    <div className="vc" ref={(el) => void ((ctl.cue = el), ctl.requestDraw())}>
      {items && !editing && (
        <button
          type="button"
          className="vc-button"
          tabIndex={-1}
          aria-label={vi.validation.pick}
          onMouseDown={(e) => {
            // Toggled on the press: the macOS webview may send a second click (see pressClick.ts).
            e.preventDefault();
            setOpen((o) => !o);
          }}
        >
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M1.5 3.5h7L5 7.5z" />
          </svg>
        </button>
      )}
      {open && items && (
        <div className="vc-list" role="listbox" aria-label={vi.validation.pick} onMouseDown={(e) => e.preventDefault()}>
          {items.map((item, i) => (
            <div
              key={`${i}:${item.input}`}
              role="option"
              aria-selected={false}
              className="vc-item"
              onMouseUp={() => {
                setOpen(false);
                void pick(active.row, active.col, item);
              }}
            >
              {item.text || " "}
            </div>
          ))}
        </div>
      )}
      {prompt && !open && (
        <div className="vc-prompt">
          {prompt.promptTitle && <div className="vc-prompt-title">{prompt.promptTitle}</div>}
          {prompt.prompt && <div>{prompt.prompt}</div>}
        </div>
      )}
    </div>
  );
}
