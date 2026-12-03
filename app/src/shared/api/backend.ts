// Bridge to Rust through Tauri commands. In a plain browser (npm run dev,
// no Tauri) an in-memory mock is used to try out the UI.
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Backend, RecalcDone } from "./types";
import { createMockBackend } from "./mock";

const tauriBackend: Backend = {
  sheetList: () => invoke("sheet_list"),
  getRange: (sheet, range) => invoke("get_range", { sheet, range }),
  sheetLayout: (sheet) => invoke("sheet_layout", { sheet }),
  cellStyle: (sheet, row, col) => invoke("cell_style", { sheet, row, col }),
  applyStyle: (sheet, ranges, patch) => invoke("apply_style", { sheet, ranges, patch }),
  mergeLosesData: (sheet, range) => invoke("merge_loses_data", { sheet, range }),
  mergeCells: (sheet, range) => invoke("merge_cells", { sheet, range }),
  unmergeCells: (sheet, range) => invoke("unmerge_cells", { sheet, range }),
  setColWidth: (sheet, first, last, px) => invoke("set_col_width", { sheet, first, last, px }),
  setRowHeight: (sheet, first, last, px, custom) => invoke("set_row_height", { sheet, first, last, px, custom }),
  formatPreview: (value, numFmt) => invoke("format_preview", { value, numFmt }),
  saveWorkbook: () => invoke("save_workbook"),
  saveWorkbookAs: () => invoke("save_workbook_as"),
  askConfirm: (message, ok, cancel) => invoke("ask_confirm", { message, ok, cancel }),
  getCellInput: (sheet, row, col) => invoke("get_cell_input", { sheet, row, col }),
  setCell: (sheet, row, col, input) => invoke("set_cell", { sheet, row, col, input }),
  clearRanges: (sheet, ranges) => invoke("clear_ranges", { sheet, ranges }),
  selectionStats: (sheet, ranges) => invoke("selection_stats", { sheet, ranges }),
  openWorkbook: () => invoke("open_workbook"),
  onRecalculated: (cb) => listen<RecalcDone>("workbook-recalculated", (e) => cb(e.payload)),
  debugFillRows: (sheet, rows) => invoke("debug_fill_rows", { sheet, rows }),
};

export const backend: Backend = isTauri() ? tauriBackend : createMockBackend();
