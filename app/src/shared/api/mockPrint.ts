// Mock of page setup and printing for the browser (UI development only):
// settings are kept per sheet, nothing is laid out, printed or exported.
import type { PageSetupView, PrintBackend } from "./printTypes";

export function defaultPageSetup(): PageSetupView {
  return {
    setup: {
      paper: "a4",
      orientation: "portrait",
      scaling: { kind: "percent", percent: 100 },
      margins: { left: 0.7, right: 0.7, top: 0.75, bottom: 0.75, header: 0.3, footer: 0.3 },
      centerHorizontally: false,
      centerVertically: false,
      gridlines: false,
      rowBreaks: [],
      colBreaks: [],
      header: "",
      footer: "&CTrang &P / &N",
      firstPageNumber: null,
    },
    printArea: "",
    titleRows: "",
    titleCols: "",
  };
}

export function mockPrint(): PrintBackend {
  const setups = new Map<number, PageSetupView>();
  const get = (sheet: number) => setups.get(sheet) ?? defaultPageSetup();
  return {
    async getPageSetup(sheet) {
      return structuredClone(get(sheet));
    },
    async setPageSetup(sheet, view) {
      setups.set(sheet, structuredClone(view));
    },
    async insertPageBreak(sheet, row, col) {
      const v = get(sheet);
      if (row > 1) v.setup.rowBreaks = [...new Set([...v.setup.rowBreaks, row - 1])].sort((a, b) => a - b);
      if (col > 1) v.setup.colBreaks = [...new Set([...v.setup.colBreaks, col - 1])].sort((a, b) => a - b);
      setups.set(sheet, v);
    },
    async removePageBreak(sheet, row, col) {
      const v = get(sheet);
      const before = v.setup.rowBreaks.length + v.setup.colBreaks.length;
      v.setup.rowBreaks = v.setup.rowBreaks.filter((b) => b !== row - 1);
      v.setup.colBreaks = v.setup.colBreaks.filter((b) => b !== col - 1);
      setups.set(sheet, v);
      return v.setup.rowBreaks.length + v.setup.colBreaks.length < before;
    },
    async pageCount() {
      return 1;
    },
    async previewPageCount(_sheet: number, view: PageSetupView) {
      return view.setup.scaling.kind === "fit" ? 1 : 3;
    },
    async exportPdf() {
      return null;
    },
    async exportCsv() {
      return false;
    },
    async printSheet() {
      throw new Error("mock: cannot print");
    },
  };
}
