import { useEffect } from "react";
import { vi } from "./shared/i18n/vi";
import { useWorkbook } from "./shared/state/workbook";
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
  useEffect(() => {
    void loadSheets();
  }, [loadSheets]);

  return (
    <div className="app">
      <TitleBar fileName={vi.untitled} />
      <MenuBar />
      <Toolbar />
      <FormulaBar />
      <Grid />
      <SheetTabs />
      <StatusBar />
    </div>
  );
}
