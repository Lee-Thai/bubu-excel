// A grid of cell colours plus a "no colour"/"automatic" choice.
import { CELL_COLORS } from "./palette";
import "./ColorGrid.css";

interface Props {
  value: string | null;
  noneLabel: string;
  onPick(color: string | null): void;
}

export function ColorGrid({ value, noneLabel, onPick }: Props) {
  return (
    <div className="color-grid">
      <button type="button" className={`color-none${value === null ? " on" : ""}`} onClick={() => onPick(null)} tabIndex={-1}>
        {noneLabel}
      </button>
      {CELL_COLORS.map((row, i) => (
        <div key={i} className="color-row">
          {row.map((c) => (
            <button
              key={c}
              type="button"
              className={`color-swatch${value?.toUpperCase() === c ? " on" : ""}`}
              style={{ background: c }}
              title={c}
              aria-label={c}
              tabIndex={-1}
              onClick={() => onPick(c)}
            />
          ))}
        </div>
      ))}
    </div>
  );
}
