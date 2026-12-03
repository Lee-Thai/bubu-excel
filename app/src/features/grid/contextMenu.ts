// What the right-click menu on the grid offers, depending on where it was opened.
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { selectionRange } from "../../shared/state/selection";
import { shortcut, type MenuEntry } from "../../shared/ui/menu";
import { useWorkbook } from "../../shared/state/workbook";
import { copySelection, pasteSelection } from "../clipboard/actions";
import { deleteSelection, hideSelection, insertAtSelection } from "../structure/actions";
import type { Hit } from "./hit";

function clipboardEntries(): MenuEntry[] {
  const m = vi.editMenu;
  return [
    { label: m.cut, shortcut: shortcut("X"), run: () => void copySelection(true) },
    { label: m.copy, shortcut: shortcut("C"), run: () => void copySelection(false) },
    { label: m.paste, shortcut: shortcut("V"), run: () => void pasteSelection("all") },
    { label: m.pasteValues, shortcut: shortcut("V", true), run: () => void pasteSelection("values") },
  ];
}

async function clearContents() {
  const st = useWorkbook.getState();
  try {
    await backend.clearRanges(st.sheet, [selectionRange(st.selection)]);
    useWorkbook.setState({ dirty: true });
    st.dataChanged();
  } catch (e) {
    st.reportError(e);
  }
}

export function contextEntries(hit: Hit): MenuEntry[] {
  const c = vi.contextMenu;
  const out = clipboardEntries();
  const sep = (e: MenuEntry): MenuEntry => ({ ...e, separator: true });
  if (hit.area === "row-header") {
    out.push(
      sep({ label: c.insertRows, run: () => void insertAtSelection("rows") }),
      { label: c.deleteRows, run: () => void deleteSelection("rows") },
      sep({ label: c.hideRows, run: () => void hideSelection("rows", true) }),
      { label: c.unhideRows, run: () => void hideSelection("rows", false) },
    );
  } else if (hit.area === "col-header") {
    out.push(
      sep({ label: c.insertCols, run: () => void insertAtSelection("cols") }),
      { label: c.deleteCols, run: () => void deleteSelection("cols") },
      sep({ label: c.hideCols, run: () => void hideSelection("cols", true) }),
      { label: c.unhideCols, run: () => void hideSelection("cols", false) },
    );
  } else {
    out.push(
      sep({ label: c.insertRows, run: () => void insertAtSelection("rows") }),
      { label: c.insertCols, run: () => void insertAtSelection("cols") },
      { label: c.deleteRows, run: () => void deleteSelection("rows") },
      { label: c.deleteCols, run: () => void deleteSelection("cols") },
      sep({ label: c.clear, run: () => void clearContents() }),
    );
  }
  return out;
}
