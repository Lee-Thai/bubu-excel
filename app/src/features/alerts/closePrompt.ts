// Closing the window or quitting with unsaved changes: "Lưu thay đổi trước khi đóng?".
import { backend } from "../../shared/api/backend";
import { saveOrDiscard, useWorkbook } from "../../shared/state/workbook";

let asking = false;

export async function confirmClose() {
  // ⌘Q pressed again while the question is open.
  if (asking) return;
  asking = true;
  try {
    const st = useWorkbook.getState();
    if (st.editing) await st.commitEdit(null);
    if (await saveOrDiscard(useWorkbook.getState)) await backend.quitApp();
  } finally {
    asking = false;
  }
}
