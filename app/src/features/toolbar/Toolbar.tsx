// Toolbar from the artboard: font, B/I/U, alignment, number formats, borders, colours, merge.
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { vi } from "../../shared/i18n/vi";
import { applyBorders, applyStyle, mergeSelection, toggle, toggleMerge, unmergeSelection, type BorderPreset } from "../format/actions";
import { ColorGrid } from "../format/ColorGrid";
import { adjustDecimals } from "../format/numberFormats";
import { FONT_NAMES, FONT_SIZES } from "../format/palette";
import { useActiveStyle } from "../format/useActiveStyle";
import { icons } from "./icons";
import "./Toolbar.css";
import { pressClick } from "../../shared/ui/pressClick";
import { useWorkbook } from "../../shared/state/workbook";
import { sortSelection, toggleFilter } from "../data/actions";
import { printSheet } from "../print/actions";

const t = vi.toolbar;

interface BtnProps {
  label: string;
  children: ReactNode;
  className?: string;
  on?: boolean;
  onClick?: () => void;
  disabled?: boolean;
}

function Btn({ label, children, className, on, onClick, disabled }: BtnProps) {
  return (
    <button
      type="button"
      className={`tb-btn ${on ? "on" : ""} ${className ?? ""}`}
      aria-label={label}
      aria-pressed={on}
      title={label}
      tabIndex={-1}
      disabled={disabled}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

/** A button with a dropdown panel (borders, colours). */
function Drop({
  label,
  icon,
  swatch,
  align,
  children,
}: {
  label: string;
  icon: ReactNode;
  swatch?: string | null;
  align?: "right";
  children(close: () => void): ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const [shift, setShift] = useState(0);
  // Keep the panel inside the window: near the right edge, slide it left.
  useLayoutEffect(() => {
    const el = panel.current;
    if (!open || !el) return setShift(0);
    const r = el.getBoundingClientRect();
    const over = r.right - shift - (window.innerWidth - 8);
    setShift(over > 0 ? over : 0);
  }, [open]);
  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && setOpen(false);
    window.addEventListener("mousedown", close);
    return () => window.removeEventListener("mousedown", close);
  }, [open]);
  return (
    <div className="tb-drop" ref={ref}>
      <Btn label={label} on={open} className={align ? "tb-arrow" : undefined} onClick={() => setOpen(!open)}>
        <span className="tb-drop-icon">
          {icon}
          {swatch !== undefined && <span className="tb-swatch" style={{ background: swatch ?? "transparent" }} />}
        </span>
      </Btn>
      {open && (
        <div className="tb-panel" ref={panel} style={shift ? { left: -shift } : undefined}>
          {children(() => setOpen(false))}
        </div>
      )}
    </div>
  );
}

const Sep = () => <div className="tb-sep" />;

const SORT_ITEMS: [string, boolean][] = [
  [vi.dataMenu.sortAsc, false],
  [vi.dataMenu.sortDesc, true],
];

const BORDER_PRESETS: [BorderPreset, string][] = [
  ["all", t.borderAll],
  ["outside", t.borderOutside],
  ["bottom", t.borderBottom],
  ["thickBottom", t.borderThickBottom],
  ["none", t.borderNone],
];

const MERGE_ITEMS: [string, () => Promise<void>][] = [
  [t.mergeShort, () => mergeSelection("center")],
  [t.unmerge, unmergeSelection],
];

export function Toolbar() {
  const s = useActiveStyle();
  const canUndo = useWorkbook((w) => w.canUndo);
  const canRedo = useWorkbook((w) => w.canRedo);
  const [fill, setFill] = useState<string | null>("#FFFF00");
  const [color, setColor] = useState<string | null>("#FF0000");
  const fmt = s?.numFmt ?? "General";
  const h = s?.hAlign;

  return (
    <div
      className="toolbar"
      // Keeps the grid focused and makes single clicks reliable (see pressClick).
      {...pressClick}
    >
      <Btn label={t.undo} disabled={!canUndo} onClick={() => void useWorkbook.getState().undo()}>
        {icons.undo}
      </Btn>
      <Btn label={t.redo} disabled={!canRedo} onClick={() => void useWorkbook.getState().redo()}>
        {icons.redo}
      </Btn>
      <Btn label={t.print} onClick={() => void printSheet()}>
        {icons.print}
      </Btn>
      <Sep />
      <select
        className="tb-select"
        style={{ width: 130 }}
        aria-label={t.font}
        title={t.font}
        value={s?.fontName ?? "Calibri"}
        onChange={(e) => void applyStyle({ fontName: e.target.value })}
      >
        {[...new Set([s?.fontName ?? "Calibri", ...FONT_NAMES])].map((f) => (
          <option key={f}>{f}</option>
        ))}
      </select>
      <select
        className="tb-select"
        style={{ width: 64 }}
        aria-label={t.fontSize}
        title={t.fontSize}
        value={String(s?.fontSize ?? 11)}
        onChange={(e) => void applyStyle({ fontSize: Number(e.target.value) })}
      >
        {[...new Set([s?.fontSize ?? 11, ...FONT_SIZES])].sort((a, b) => a - b).map((n) => (
          <option key={n}>{n}</option>
        ))}
      </select>
      <Sep />
      <Btn label={t.bold} className="tb-text tb-bold" on={s?.bold} onClick={() => void toggle("bold")}>B</Btn>
      <Btn label={t.italic} className="tb-text tb-italic" on={s?.italic} onClick={() => void toggle("italic")}>I</Btn>
      <Btn label={t.underline} className="tb-text tb-underline" on={s?.underline} onClick={() => void toggle("underline")}>U</Btn>
      <Drop label={t.textColor} icon={<span className="tb-text">A</span>} swatch={color}>
        {(close) => (
          <ColorGrid
            value={s?.color ?? null}
            noneLabel={t.automatic}
            onPick={(c) => {
              setColor(c);
              close();
              void applyStyle({ color: c });
            }}
          />
        )}
      </Drop>
      <Sep />
      <Btn label={t.alignLeft} on={h === "left"} onClick={() => void applyStyle({ hAlign: h === "left" ? "general" : "left" })}>{icons.alignLeft}</Btn>
      <Btn label={t.alignCenter} on={h === "center"} onClick={() => void applyStyle({ hAlign: h === "center" ? "general" : "center" })}>{icons.alignCenter}</Btn>
      <Btn label={t.alignRight} on={h === "right"} onClick={() => void applyStyle({ hAlign: h === "right" ? "general" : "right" })}>{icons.alignRight}</Btn>
      <Btn label={t.wrap} on={s?.wrap} onClick={() => void toggle("wrap")}>{icons.wrap}</Btn>
      <Sep />
      <Btn label={t.currency} className="tb-text" onClick={() => void applyStyle({ numFmt: '_-* #,##0 "₫"_-;-* #,##0 "₫"_-;_-* "-" "₫"_-;_-@_-' })}>Đ</Btn>
      <Btn label={t.percent} className="tb-text" onClick={() => void applyStyle({ numFmt: "0%" })}>%</Btn>
      <Btn label={t.thousands} className="tb-text tb-small" onClick={() => void applyStyle({ numFmt: "#,##0" })}>000</Btn>
      <Btn label={t.decreaseDecimal} className="tb-text tb-small" onClick={() => void applyStyle({ numFmt: adjustDecimals(fmt, -1) })}>.0←</Btn>
      <Btn label={t.increaseDecimal} className="tb-text tb-small" onClick={() => void applyStyle({ numFmt: adjustDecimals(fmt, 1) })}>.00→</Btn>
      <Sep />
      <Drop label={t.borders} icon={icons.borders}>
        {(close) => (
          <div className="tb-menu">
            {BORDER_PRESETS.map(([p, label]) => (
              <button
                key={p}
                type="button"
                className="tb-menu-item"
                tabIndex={-1}
                onClick={() => {
                  close();
                  void applyBorders(p);
                }}
              >
                {label}
              </button>
            ))}
          </div>
        )}
      </Drop>
      <Drop label={t.fillColor} icon={icons.fillColor} swatch={fill}>
        {(close) => (
          <ColorGrid
            value={s?.fill ?? null}
            noneLabel={t.noColor}
            onPick={(c) => {
              setFill(c);
              close();
              void applyStyle({ fill: c });
            }}
          />
        )}
      </Drop>
      <div className="tb-split">
        <Btn label={t.merge} className="tb-wide" onClick={() => void toggleMerge()}>
          {icons.merge}
          <span className="tb-label">{t.mergeShort}</span>
        </Btn>
        <Drop label={t.mergeOptions} icon={icons.chevronDown} align="right">
          {(close) => (
            <div className="tb-menu">
              {MERGE_ITEMS.map(([label, run]) => (
                <button
                  key={label}
                  type="button"
                  className="tb-menu-item"
                  tabIndex={-1}
                  onClick={() => {
                    close();
                    void run();
                  }}
                >
                  {label}
                </button>
              ))}
            </div>
          )}
        </Drop>
      </div>
      <Sep />
      <Btn label={t.filter} onClick={() => void toggleFilter()}>
        {icons.filter}
      </Btn>
      <Drop label={t.sort} icon={icons.sort} align="right">
        {(close) => (
          <div className="tb-menu">
            {SORT_ITEMS.map(([label, descending]) => (
              <button
                key={label}
                type="button"
                className="tb-menu-item"
                tabIndex={-1}
                onClick={() => {
                  close();
                  void sortSelection(descending);
                }}
              >
                {label}
              </button>
            ))}
          </div>
        )}
      </Drop>
    </div>
  );
}
