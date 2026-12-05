// Page setup, printing and export (sprint 8), as the Rust side sends them.

export type Paper = "a4" | "a3" | "a5" | "letter" | "legal";
export type Orientation = "portrait" | "landscape";
/** Percent of the normal size, or fit to pages (`tall` 0 = as many as needed). */
export type Scaling = { kind: "percent"; percent: number } | { kind: "fit"; wide: number; tall: number };

/** Margins in inches, as stored in xlsx. */
export interface Margins {
  left: number;
  right: number;
  top: number;
  bottom: number;
  header: number;
  footer: number;
}

export interface PageSetup {
  paper: Paper;
  orientation: Orientation;
  scaling: Scaling;
  margins: Margins;
  centerHorizontally: boolean;
  centerVertically: boolean;
  gridlines: boolean;
  /** A page starts after each of these rows / columns. */
  rowBreaks: number[];
  colBreaks: number[];
  /** Excel codes: &L &C &R sections, &P page, &N pages... */
  header: string;
  footer: string;
  firstPageNumber: number | null;
}

/** The page setup dialog: the setup plus the print area and titles as typed. */
export interface PageSetupView {
  setup: PageSetup;
  /** "A1:G50, I1:K20", empty for none. */
  printArea: string;
  /** "1:2", empty for none. */
  titleRows: string;
  /** "A:B", empty for none. */
  titleCols: string;
}

export interface PrintBackend {
  getPageSetup(sheet: number): Promise<PageSetupView>;
  /** Rejects with a message when the print area or titles cannot be read. */
  setPageSetup(sheet: number, view: PageSetupView): Promise<void>;
  /** Page break above and left of the cell. */
  insertPageBreak(sheet: number, row: number, col: number): Promise<void>;
  /** False if no page break starts at the cell. */
  removePageBreak(sheet: number, row: number, col: number): Promise<boolean>;
  pageCount(sheet: number): Promise<number>;
  /** Pages with the dialog's settings, before they are applied; rejects if a field cannot be read. */
  previewPageCount(sheet: number, view: PageSetupView): Promise<number>;
  /** Asks for a path; the page count once written, null if cancelled. */
  exportPdf(sheet: number): Promise<number | null>;
  /** Asks for a path; false if cancelled. */
  exportCsv(sheet: number): Promise<boolean>;
  /** Opens the sheet's PDF in the system viewer to print; resolves to the page count. */
  printSheet(sheet: number): Promise<number>;
}
