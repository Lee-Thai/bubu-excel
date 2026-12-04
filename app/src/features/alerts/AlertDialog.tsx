// The alert dialog, following artboard docs/design/reference/Alerts.dc.html.
import { useEffect, useRef } from "react";
import { answerAlert, useAlerts } from "../../shared/state/alerts";
import { focusGrid } from "../../shared/state/focus";
import "./AlertDialog.css";

const ICONS = {
  error: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M9 9l6 6M15 9l-6 6" />
    </>
  ),
  warn: (
    <>
      <path d="M12 4 3 20h18L12 4z" />
      <path d="M12 10v4M12 17.5v.01" />
    </>
  ),
  info: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v5M12 8v.01" />
    </>
  ),
};

export function AlertDialog() {
  const alert = useAlerts((s) => s.current);
  const primary = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!alert) return;
    primary.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      // Keys belong to the dialog while it is open.
      e.stopPropagation();
      if (e.key === "Escape") {
        e.preventDefault();
        close(null);
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [alert]);

  if (!alert) return null;

  function close(id: string | null) {
    answerAlert(id);
    // The answer may reopen the cell editor, which takes focus itself.
    if (!useAlerts.getState().current) requestAnimationFrame(() => document.activeElement === document.body && focusGrid());
  }

  return (
    <div className="al-overlay">
      <div className={`al al-${alert.icon}`} role="alertdialog" aria-modal="true" aria-labelledby="al-title" aria-describedby="al-message">
        <div className="al-head">
          <span className="al-icon">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
              {ICONS[alert.icon]}
            </svg>
          </span>
          <span id="al-title" className="al-title">
            {alert.title}
          </span>
        </div>
        <div id="al-message" className="al-message">
          {alert.message}
        </div>
        {alert.code && <div className="al-code">{alert.code}</div>}
        <div className="al-buttons">
          {alert.buttons.map((b) => (
            <button key={b.id} ref={b.primary ? primary : undefined} type="button" className={b.primary ? "al-btn primary" : "al-btn"} onClick={() => close(b.id)}>
              {b.label}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
