// Alert dialogs (artboard docs/design/reference/Alerts.dc.html), one at a time.
import { create } from "zustand";

export interface AlertButton<Id extends string = string> {
  id: Id;
  label: string;
  primary?: boolean;
}

export interface Alert<Id extends string = string> {
  icon: "error" | "warn" | "info";
  title: string;
  message: string;
  /** Shown in a monospace box under the message (a formula, a cell). */
  code?: string;
  buttons: AlertButton<Id>[];
}

interface Shown extends Alert {
  /** Called with the button clicked, or null for Esc. */
  resolve(id: string | null): void;
}

export const useAlerts = create<{ current: Shown | null; queue: Shown[] }>(() => ({ current: null, queue: [] }));

/** Shows the alert and resolves with the id of the button clicked, or null if dismissed with Esc. */
export function showAlert<Id extends string>(alert: Alert<Id>): Promise<Id | null> {
  // Take focus from the grid so typing does not start editing a cell.
  if (typeof document !== "undefined") (document.activeElement as HTMLElement | null)?.blur();
  return new Promise((resolve) => {
    const shown: Shown = { ...alert, resolve: resolve as (id: string | null) => void };
    const { current, queue } = useAlerts.getState();
    if (current) useAlerts.setState({ queue: [...queue, shown] });
    else useAlerts.setState({ current: shown });
  });
}

/** Closes the current alert with `id` and shows the next one waiting, if any. */
export function answerAlert(id: string | null) {
  const { current, queue } = useAlerts.getState();
  if (!current) return;
  useAlerts.setState({ current: queue[0] ?? null, queue: queue.slice(1) });
  current.resolve(id);
}
