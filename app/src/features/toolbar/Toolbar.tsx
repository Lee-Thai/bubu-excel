// Toolbar from the artboard. Sprint 1 only has the UI; the features come in Sprints 3-4.
import type { ReactNode } from "react";
import { vi } from "../../shared/i18n/vi";
import { icons } from "./icons";
import "./Toolbar.css";

const t = vi.toolbar;

function Btn({ label, children, className }: { label: string; children: ReactNode; className?: string }) {
  return (
    <button type="button" className={`tb-btn ${className ?? ""}`} aria-label={label} title={label} tabIndex={-1}>
      {children}
    </button>
  );
}

function Select({ label, value, width }: { label: string; value: string; width: number }) {
  return (
    <div className="tb-select" style={{ width }} aria-label={label} title={label}>
      <span>{value}</span>
      <span className="tb-caret" aria-hidden="true">
        ▾
      </span>
    </div>
  );
}

const Sep = () => <div className="tb-sep" />;

export function Toolbar() {
  return (
    <div className="toolbar" onMouseDown={(e) => e.preventDefault()}>
      <Btn label={t.undo}>{icons.undo}</Btn>
      <Btn label={t.redo}>{icons.redo}</Btn>
      <Btn label={t.print}>{icons.print}</Btn>
      <Sep />
      <Select label={t.font} value="Calibri" width={120} />
      <Select label={t.fontSize} value="11" width={64} />
      <Sep />
      <Btn label={t.bold} className="tb-text tb-bold">B</Btn>
      <Btn label={t.italic} className="tb-text tb-italic">I</Btn>
      <Btn label={t.underline} className="tb-text tb-underline">U</Btn>
      <Sep />
      <Btn label={t.alignLeft}>{icons.alignLeft}</Btn>
      <Btn label={t.alignCenter}>{icons.alignCenter}</Btn>
      <Btn label={t.alignRight}>{icons.alignRight}</Btn>
      <Sep />
      <Btn label={t.currency} className="tb-text">Đ</Btn>
      <Btn label={t.percent} className="tb-text">%</Btn>
      <Btn label={t.thousands} className="tb-text tb-small">000</Btn>
      <Btn label={t.decreaseDecimal} className="tb-text tb-small">.0←</Btn>
      <Btn label={t.increaseDecimal} className="tb-text tb-small">.00→</Btn>
      <Sep />
      <Btn label={t.borders}>{icons.borders}</Btn>
      <Btn label={t.fillColor}>{icons.fillColor}</Btn>
      <Btn label={t.merge}>{icons.merge}</Btn>
      <Sep />
      <Btn label={t.filter}>{icons.filter}</Btn>
      <Btn label={t.sort}>{icons.sort}</Btn>
    </div>
  );
}
