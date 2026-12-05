//! Printing settings of each sheet: page setup, print area, print titles and
//! manual page breaks. They are kept by sheet id, outside IronCalc, and are not
//! undo steps (like Excel's Page Setup). bubu-xlsx loads them from the file and
//! writes them back when saving.

use std::collections::{HashMap, HashSet};

use bubu_model::{CellRange, PageSetup, PrintTitles};

use crate::print_names::{PRINT_AREA, PRINT_TITLES};
use crate::{Engine, EngineError, Result};

/// The printing settings of all sheets, by sheet id.
#[derive(Debug, Default)]
pub(crate) struct PrintSettings {
    setups: HashMap<u32, PageSetup>,
    /// Sheets whose page setup was changed in the app (written instead of copied when saving).
    edited: HashSet<u32>,
    areas: HashMap<u32, Vec<CellRange>>,
    titles: HashMap<u32, PrintTitles>,
}

impl Engine {
    /// The page setup of a sheet (Excel's defaults if the file had none).
    pub fn page_setup(&self, sheet: u32) -> Result<PageSetup> {
        let id = self.sheet_id(sheet)?;
        Ok(self.print.setups.get(&id).cloned().unwrap_or_default())
    }

    /// Changes the page setup of a sheet.
    pub fn set_page_setup(&mut self, sheet: u32, mut setup: PageSetup) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        setup.row_breaks.sort_unstable();
        setup.row_breaks.dedup();
        setup.col_breaks.sort_unstable();
        setup.col_breaks.dedup();
        self.print.setups.insert(id, setup);
        self.print.edited.insert(id);
        Ok(())
    }

    /// The page setup read from the file (not an edit).
    pub fn load_page_setup(&mut self, sheet: u32, setup: PageSetup) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        self.print.setups.insert(id, setup);
        self.print.edited.remove(&id);
        Ok(())
    }

    /// Whether the page setup was changed in the app since the file was opened.
    pub fn page_setup_edited(&self, sheet: u32) -> bool {
        self.sheet_id(sheet)
            .map(|id| self.print.edited.contains(&id))
            .unwrap_or(false)
    }

    /// The print area: the areas printed, each on its own pages; empty for the whole sheet.
    pub fn print_areas(&self, sheet: u32) -> Result<Vec<CellRange>> {
        let id = self.sheet_id(sheet)?;
        let mut areas = self.print.areas.get(&id).cloned().unwrap_or_default();
        for a in &mut areas {
            a.sheet = sheet;
        }
        Ok(areas)
    }

    pub fn set_print_areas(&mut self, sheet: u32, areas: Vec<CellRange>) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        if areas.is_empty() {
            self.print.areas.remove(&id);
        } else {
            self.print.areas.insert(id, areas);
        }
        Ok(())
    }

    /// Rows and columns repeated on every page.
    pub fn print_titles(&self, sheet: u32) -> Result<PrintTitles> {
        let id = self.sheet_id(sheet)?;
        Ok(self.print.titles.get(&id).copied().unwrap_or_default())
    }

    pub fn set_print_titles(&mut self, sheet: u32, titles: PrintTitles) -> Result<()> {
        let id = self.sheet_id(sheet)?;
        if titles == PrintTitles::default() {
            self.print.titles.remove(&id);
        } else {
            self.print.titles.insert(id, titles);
        }
        Ok(())
    }

    /// Takes `_xlnm.Print_Area` and `_xlnm.Print_Titles` out of IronCalc's
    /// defined names (it would save them cut short); `read` gives the original
    /// formulas of each sheet (by index), read from the file, for the engine
    /// to keep itself.
    pub fn take_print_names(&mut self, read: &[(u32, &str, &str)]) -> Result<()> {
        let names: Vec<(String, Option<u32>)> = self
            .model()
            .workbook
            .get_defined_names_with_scope()
            .into_iter()
            .filter(|(n, _, _)| n.eq_ignore_ascii_case(PRINT_AREA) || n.eq_ignore_ascii_case(PRINT_TITLES))
            .map(|(n, s, _)| (n, s))
            .collect();
        for (name, scope) in names {
            self.model_mut()
                .delete_defined_name(&name, scope)
                .map_err(EngineError::Engine)?;
        }
        for &(sheet, name, formula) in read {
            if name.eq_ignore_ascii_case(PRINT_AREA) {
                let areas = crate::print_names::parse_print_area(formula, sheet);
                self.set_print_areas(sheet, areas)?;
            } else if name.eq_ignore_ascii_case(PRINT_TITLES) {
                self.set_print_titles(sheet, crate::print_names::parse_print_titles(formula))?;
            }
        }
        Ok(())
    }

    /// Inserts a manual page break above and to the left of the cell, as Excel
    /// does: none above row 1 or left of column A.
    pub fn insert_page_break(&mut self, sheet: u32, row: u32, col: u32) -> Result<()> {
        let mut setup = self.page_setup(sheet)?;
        if row > 1 && !setup.row_breaks.contains(&(row - 1)) {
            setup.row_breaks.push(row - 1);
        }
        if col > 1 && !setup.col_breaks.contains(&(col - 1)) {
            setup.col_breaks.push(col - 1);
        }
        self.set_page_setup(sheet, setup)
    }

    /// Removes the manual page breaks touching the cell (above it or to its left).
    /// Returns whether there was one.
    pub fn remove_page_break(&mut self, sheet: u32, row: u32, col: u32) -> Result<bool> {
        let mut setup = self.page_setup(sheet)?;
        let before = setup.row_breaks.len() + setup.col_breaks.len();
        setup.row_breaks.retain(|&r| r != row.saturating_sub(1));
        setup.col_breaks.retain(|&c| c != col.saturating_sub(1));
        let removed = setup.row_breaks.len() + setup.col_breaks.len() != before;
        if removed {
            self.set_page_setup(sheet, setup)?;
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use bubu_model::{Orientation, Scaling};

    use super::*;

    #[test]
    fn keeps_settings_by_sheet_across_moves() {
        let mut e = Engine::new_empty().unwrap();
        e.add_sheet(0).unwrap();
        let setup = PageSetup {
            orientation: Orientation::Landscape,
            scaling: Scaling::Fit { wide: 1, tall: 1 },
            ..Default::default()
        };
        e.set_page_setup(1, setup.clone()).unwrap();
        e.set_print_areas(1, vec![CellRange::new(1, 1, 1, 20, 5)])
            .unwrap();
        assert!(e.page_setup_edited(1) && !e.page_setup_edited(0));
        e.move_sheet(1, 0).unwrap();
        assert_eq!(e.page_setup(0).unwrap(), setup);
        assert_eq!(e.print_areas(0).unwrap(), vec![CellRange::new(0, 1, 1, 20, 5)]);
        assert_eq!(e.page_setup(1).unwrap(), PageSetup::default());
    }

    #[test]
    fn inserts_and_removes_page_breaks() {
        let mut e = Engine::new_empty().unwrap();
        e.insert_page_break(0, 21, 1).unwrap();
        e.insert_page_break(0, 41, 4).unwrap();
        e.insert_page_break(0, 21, 1).unwrap();
        let s = e.page_setup(0).unwrap();
        assert_eq!((s.row_breaks, s.col_breaks), (vec![20, 40], vec![3]));
        assert!(e.remove_page_break(0, 41, 4).unwrap());
        assert!(!e.remove_page_break(0, 30, 1).unwrap());
        let s = e.page_setup(0).unwrap();
        assert_eq!((s.row_breaks, s.col_breaks), (vec![20], vec![]));
    }

    #[test]
    fn takes_print_names_out_of_ironcalc() {
        let mut e = Engine::new_empty().unwrap();
        e.model_mut()
            .new_defined_name(PRINT_TITLES, Some(0), "Sheet1!$A:$B")
            .unwrap();
        e.model_mut()
            .new_defined_name("Rate", None, "Sheet1!$A$1")
            .unwrap();
        e.take_print_names(&[
            (0, PRINT_TITLES, "Sheet1!$A:$B,Sheet1!$1:$2"),
            (0, PRINT_AREA, "Sheet1!$A$1:$C$9"),
        ])
        .unwrap();
        let left: Vec<String> = e
            .model()
            .workbook
            .get_defined_names_with_scope()
            .into_iter()
            .map(|(n, _, _)| n)
            .collect();
        assert_eq!(left, vec!["Rate".to_string()]);
        assert_eq!(
            e.print_titles(0).unwrap(),
            PrintTitles {
                rows: Some((1, 2)),
                cols: Some((1, 2))
            }
        );
        assert_eq!(e.print_areas(0).unwrap(), vec![CellRange::new(0, 1, 1, 9, 3)]);
    }
}
