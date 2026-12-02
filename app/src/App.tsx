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
import "./App.css";

export default function App() {
  const loadSheets = useWorkbook((s) => s.loadSheets);
  const fileName = useWorkbook((s) => s.fileName);
  useEffect(() => {
    void loadSheets();
  }, [loadSheets]);

  // ⌘O / Ctrl+O: open a file. Caught in the capture phase so the grid does not handle the key.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = isMac ? e.metaKey : e.ctrlKey;
      if (mod && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "o") {
        e.preventDefault();
        e.stopPropagation();
        void useWorkbook.getState().openFile();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  // The background full recalculation after opening a file has finished.
  useEffect(() => {
    const off = backend.onRecalculated((done) => useWorkbook.getState().recalculated(done));
    return () => void off.then((f) => f());
  }, []);

  return (
    <div className="app">
      <TitleBar fileName={fileName ?? vi.untitled} />
      <MenuBar />
      <Toolbar />
      <FormulaBar />
      <Grid />
      <SheetTabs />
      <StatusBar />
    </div>
  );
}
