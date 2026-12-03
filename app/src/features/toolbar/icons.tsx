// Toolbar icons, taken from the artboard docs/design/reference/Main.dc.html.
import type { ReactNode } from "react";

const svg = (children: ReactNode) => (
  <svg
    width="18"
    height="18"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="1.8"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
  >
    {children}
  </svg>
);

export const icons = {
  undo: svg(<><path d="M9 14 4 9l5-5" /><path d="M4 9h11a5 5 0 0 1 0 10h-3" /></>),
  redo: svg(<><path d="m15 14 5-5-5-5" /><path d="M20 9H9a5 5 0 0 0 0 10h3" /></>),
  print: svg(<><path d="M6 9V3h12v6" /><path d="M6 18H4v-8h16v8h-2" /><path d="M6 14h12v7H6z" /></>),
  alignLeft: svg(<path d="M4 6h16M4 12h10M4 18h16" />),
  alignCenter: svg(<path d="M4 6h16M7 12h10M4 18h16" />),
  alignRight: svg(<path d="M4 6h16M10 12h10M4 18h16" />),
  borders: svg(<><rect x="4" y="4" width="16" height="16" /><path d="M12 4v16M4 12h16" /></>),
  fillColor: svg(<><path d="m4 20 5-14 5 14" /><path d="M6 15h6" /><path d="M16 8h5M16 12h5" /></>),
  wrap: svg(<><path d="M4 6h16M4 12h13a3 3 0 0 1 0 6h-4" /><path d="m15 16-2 2 2 2" /><path d="M4 18h5" /></>),
  chevronDown: svg(<path d="m7 10 5 5 5-5" />),
  merge: svg(<><rect x="3" y="7" width="18" height="10" rx="1" /><path d="m9 12 3-3 3 3" /></>),
  filter: svg(<path d="M4 5h16l-6 8v6l-4-2v-4z" />),
  sort: svg(<path d="M7 4v16m0 0-3-3m3 3 3-3M17 20V4m0 0-3 3m3-3 3 3" />),
};
