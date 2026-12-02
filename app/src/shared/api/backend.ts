// Cầu nối tới Rust qua lệnh Tauri. Khi chạy trong trình duyệt thường (npm run dev,
// không có Tauri) thì dùng bản giả trong bộ nhớ để thử giao diện.
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Backend, RecalcDone } from "./types";
import { createMockBackend } from "./mock";

const tauriBackend: Backend = {
  sheetList: () => invoke("sheet_list"),
  getRange: (sheet, range) => invoke("get_range", { sheet, range }),
  getCellInput: (sheet, row, col) => invoke("get_cell_input", { sheet, row, col }),
  setCell: (sheet, row, col, input) => invoke("set_cell", { sheet, row, col, input }),
  clearRanges: (sheet, ranges) => invoke("clear_ranges", { sheet, ranges }),
  selectionStats: (sheet, ranges) => invoke("selection_stats", { sheet, ranges }),
  openWorkbook: () => invoke("open_workbook"),
  onRecalculated: (cb) => listen<RecalcDone>("workbook-recalculated", (e) => cb(e.payload)),
  debugFillRows: (sheet, rows) => invoke("debug_fill_rows", { sheet, rows }),
};

export const backend: Backend = isTauri() ? tauriBackend : createMockBackend();
