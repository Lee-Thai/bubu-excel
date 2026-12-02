// Spike Sprint 0 (decision 0003): lưới vẽ bằng canvas, nhập liệu qua <input> thật
// đặt đúng vị trí ô để IME (Telex/VNI) hoạt động. Sẽ thay bằng features/grid ở Sprint 1.
import { useEffect, useRef, useState } from "react";
import { vi } from "../../shared/i18n/vi";
import "./ImeSpike.css";

const ROWS = 4;
const COLS = 4;
const CELL_W = 160;
const CELL_H = 26;

type Pos = { r: number; c: number };

function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

export function ImeSpike() {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const [cells, setCells] = useState<string[]>(() => Array(ROWS * COLS).fill(""));
  const [sel, setSel] = useState<Pos>({ r: 0, c: 0 });
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const [composing, setComposing] = useState(false);
  const [compositionCount, setCompositionCount] = useState(0);
  const [lastCommit, setLastCommit] = useState<string | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    canvas.width = COLS * CELL_W * dpr;
    canvas.height = ROWS * CELL_H * dpr;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.fillStyle = cssVar("--surface");
    ctx.fillRect(0, 0, COLS * CELL_W, ROWS * CELL_H);
    ctx.fillStyle = cssVar("--selection");
    ctx.fillRect(sel.c * CELL_W, sel.r * CELL_H, CELL_W, CELL_H);
    ctx.strokeStyle = cssVar("--grid-line");
    for (let r = 0; r <= ROWS; r++) {
      ctx.beginPath();
      ctx.moveTo(0, r * CELL_H + 0.5);
      ctx.lineTo(COLS * CELL_W, r * CELL_H + 0.5);
      ctx.stroke();
    }
    for (let c = 0; c <= COLS; c++) {
      ctx.beginPath();
      ctx.moveTo(c * CELL_W + 0.5, 0);
      ctx.lineTo(c * CELL_W + 0.5, ROWS * CELL_H);
      ctx.stroke();
    }
    ctx.fillStyle = cssVar("--text");
    ctx.font = `${cssVar("--font-size-grid")} ${cssVar("--font-ui")}`;
    ctx.textBaseline = "middle";
    cells.forEach((v, i) => {
      const r = Math.floor(i / COLS);
      const c = i % COLS;
      if (v && !(editing && r === sel.r && c === sel.c)) {
        ctx.fillText(v, c * CELL_W + 6, r * CELL_H + CELL_H / 2, CELL_W - 12);
      }
    });
  }, [cells, sel, editing]);

  // Input luôn nằm trên ô đang chọn và giữ focus, để phím đầu tiên đi qua IME.
  useEffect(() => {
    inputRef.current?.focus();
  }, [sel, editing]);

  function commit() {
    const text = draft;
    setCells((prev) => prev.map((v, i) => (i === sel.r * COLS + sel.c ? text : v)));
    setLastCommit(text);
    setEditing(false);
    setDraft("");
    setSel((s) => ({ r: Math.min(s.r + 1, ROWS - 1), c: s.c }));
  }

  function onKeyDown(e: React.KeyboardEvent<HTMLInputElement>) {
    // Không xử lý phím khi IME đang ghép chữ, nếu không Enter sẽ cắt ngang Telex.
    if (composing || e.nativeEvent.isComposing) return;
    if (e.key === "Enter") {
      e.preventDefault();
      if (editing) commit();
      else setSel((s) => ({ r: Math.min(s.r + 1, ROWS - 1), c: s.c }));
    } else if (e.key === "Escape") {
      setEditing(false);
      setDraft("");
    }
  }

  function onCanvasClick(e: React.MouseEvent<HTMLCanvasElement>) {
    const rect = e.currentTarget.getBoundingClientRect();
    const c = Math.floor((e.clientX - rect.left) / CELL_W);
    const r = Math.floor((e.clientY - rect.top) / CELL_H);
    if (editing) commit();
    setSel({ r: Math.min(r, ROWS - 1), c: Math.min(c, COLS - 1) });
  }

  const isNfc = lastCommit === null ? null : lastCommit === lastCommit.normalize("NFC");

  return (
    <section className="ime-spike">
      <h2>{vi.imeSpike.title}</h2>
      <p>{vi.imeSpike.hint}</p>
      <div className="ime-spike-grid" style={{ width: COLS * CELL_W, height: ROWS * CELL_H }}>
        <canvas
          ref={canvasRef}
          style={{ width: COLS * CELL_W, height: ROWS * CELL_H }}
          onClick={onCanvasClick}
        />
        <input
          ref={inputRef}
          className={editing ? "ime-spike-input editing" : "ime-spike-input"}
          style={{ left: sel.c * CELL_W, top: sel.r * CELL_H, width: CELL_W, height: CELL_H }}
          value={draft}
          onChange={(e) => {
            setDraft(e.target.value);
            setEditing(true);
          }}
          onCompositionStart={() => {
            setComposing(true);
            setEditing(true);
            setCompositionCount((n) => n + 1);
          }}
          onCompositionEnd={() => setComposing(false)}
          onKeyDown={onKeyDown}
          spellCheck={false}
          autoComplete="off"
          aria-label={vi.imeSpike.title}
        />
      </div>
      <dl className="ime-spike-info">
        <dt>{vi.imeSpike.lastCommit}</dt>
        <dd>{lastCommit ?? vi.imeSpike.none}</dd>
        <dt>{vi.imeSpike.nfc}</dt>
        <dd>{isNfc === null ? vi.imeSpike.none : isNfc ? vi.imeSpike.yes : vi.imeSpike.no}</dd>
        <dt>{vi.imeSpike.compositionEvents}</dt>
        <dd>{compositionCount}</dd>
      </dl>
    </section>
  );
}
