import { useEffect } from "react";
import { vi } from "./shared/i18n/vi";
import { useWorkbook } from "./shared/state/workbook";
import { backend } from "./shared/api/backend";
import { isMac } from "./shared/platform";
import { TitleBar } from "./features/title-bar/TitleBar";
import { MenuBar } from "./features/menu/MenuBar";
import { Toolbar } from "./features/toolbar/Toolbar";
import { FormulaBar } from "./features/formula-bar/FormulaBar";
import { Grid } from "./features/grid/Grid";
import { SheetTabs } from "./features/sheet-tabs/SheetTabs";
import { StatusBar } from "./features/status-bar/StatusBar";
import { FormatDialog } from "./features/format/FormatDialog";
import { AlertDialog } from "./features/alerts/AlertDialog";
import { confirmClose } from "./features/alerts/closePrompt";
import { useAlerts } from "./shared/state/alerts";
import { ContextMenu } from "./features/context-menu/ContextMenu";
import { FilterPopup } from "./features/data/FilterPopup";
import { toggleFilter } from "./features/data/actions";
import { useFormatDialog } from "./features/format/dialogState";
import { toggle } from "./features/format/actions";
import { clearCopied, copySelection, pasteSelection } from "./features/clipboard/actions";
import { CondFormatDialog } from "./features/cond-format/CondFormatDialog";
import { ValidationDialog } from "./features/validation/ValidationDialog";
import { FindPanel } from "./features/find/FindPanel";
import { useRulesDialog } from "./features/rules/dialogs";
import { PageSetupDialog } from "./features/print/PageSetupDialog";
import { printSheet, usePageSetupDialog } from "./features/print/actions";
import "./App.css";

export default function App() {
  const loadSheets = useWorkbook((s) => s.loadSheets);
  const fileName = useWorkbook((s) => s.fileName);
  const dirty = useWorkbook((s) => s.dirty);
  useEffect(() => {
    void loadSheets();
  }, [loadSheets]);

  // App shortcuts (open, save, print, undo, formatting). Caught in the capture phase so the grid does not handle the key.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      // Small text fields (sheet rename, filter search) handle their own keys.
      if (e.target instanceof HTMLElement && e.target.closest("[data-own-keys]")) return;
      // An alert dialog takes every key while it is open.
      if (useAlerts.getState().current) return;
      const mod = isMac ? e.metaKey : e.ctrlKey;
      const st = useWorkbook.getState();
      if (e.key === "Escape" && !st.editing && st.copied) {
        clearCopied();
        return;
      }
      const k = e.key.toLowerCase();
      const dialogOpen =
        useFormatDialog.getState().open || useRulesDialog.getState().open !== null || usePageSetupDialog.getState().open;
      // Replace: ⌃H on Mac (⌘H hides the app), Ctrl+H elsewhere.
      if (k === "h" && e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey && !dialogOpen && !st.editing) {
        e.preventDefault();
        e.stopPropagation();
        useRulesDialog.getState().show("replace");
        return;
      }
      if (!mod || e.altKey) return;
      const run: Record<string, (() => void) | undefined> = {
        o: e.shiftKey ? undefined : () => void st.openFile(),
        s: () => void (e.shiftKey ? st.saveFileAs() : st.saveFile()),
        p: e.shiftKey || dialogOpen ? undefined : () => void printSheet(),
        "1": e.shiftKey || dialogOpen ? undefined : () => useFormatDialog.getState().show(),
        b: e.shiftKey || dialogOpen ? undefined : () => void toggle("bold"),
        i: e.shiftKey || dialogOpen ? undefined : () => void toggle("italic"),
        u: e.shiftKey || dialogOpen ? undefined : () => void toggle("underline"),
        // While typing in a cell, the text field undoes its own typing.
        z: st.editing || dialogOpen ? undefined : () => void (e.shiftKey ? st.redo() : st.undo()),
        y: e.shiftKey || st.editing || dialogOpen ? undefined : () => void st.redo(),
        // While typing in a cell, the text field copies and pastes its own text.
        c: e.shiftKey || st.editing || dialogOpen ? undefined : () => void copySelection(false),
        x: e.shiftKey || st.editing || dialogOpen ? undefined : () => void copySelection(true),
        v: st.editing || dialogOpen ? undefined : () => void pasteSelection(e.shiftKey ? "values" : "all"),
        l: !e.shiftKey || st.editing || dialogOpen ? undefined : () => void toggleFilter(),
        f: e.shiftKey || dialogOpen ? undefined : () => useRulesDialog.getState().show("find"),
      };
      const action = run[k] ?? (e.code === "Digit1" ? run["1"] : undefined);
      if (action) {
        e.preventDefault();
        e.stopPropagation();
        action();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  // A workbook double-clicked in Finder/Explorer: at launch, or later (macOS).
  useEffect(() => {
    const openPending = async () => {
      const path = await backend.takePendingOpen();
      if (path) await useWorkbook.getState().openPath(path);
    };
    void openPending();
    const off = backend.onOpenFile(() => void openPending());
    return () => void off.then((f) => f());
  }, []);

  // Closing the window or quitting with unsaved changes.
  useEffect(() => {
    const off = backend.onCloseRequested(() => void confirmClose());
    return () => void off.then((f) => f());
  }, []);

  // The background full recalculation after opening a file has finished.
  useEffect(() => {
    const off = backend.onRecalculated((done) => useWorkbook.getState().recalculated(done));
    return () => void off.then((f) => f());
  }, []);

  return (
    <div className="app">
      <TitleBar fileName={`${dirty ? "• " : ""}${fileName ?? vi.untitled}`} />
      <MenuBar />
      <Toolbar />
      <FormulaBar />
      <Grid />
      <SheetTabs />
      <StatusBar />
      <FormatDialog />
      <ContextMenu />
      <FilterPopup />
      <CondFormatDialog />
      <ValidationDialog />
      <PageSetupDialog />
      <FindPanel />
      <AlertDialog />
    </div>
  );
}
