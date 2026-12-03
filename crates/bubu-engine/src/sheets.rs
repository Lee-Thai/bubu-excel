//! Worksheets: add, delete, rename, move, hide, tab colour. All are undo steps.

use ironcalc::base::types::{Color, SheetState};

use crate::{Engine, EngineError, Result};

/// One worksheet as the sheet tabs show it.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetInfo {
    pub name: String,
    pub hidden: bool,
    /// Tab colour "#RRGGBB", if any.
    pub color: Option<String>,
    /// Stays the same when the sheet is renamed or moved.
    pub id: u32,
}

impl Engine {
    pub fn sheets(&self) -> Vec<SheetInfo> {
        self.model()
            .workbook
            .worksheets
            .iter()
            .map(|ws| SheetInfo {
                name: ws.name.clone(),
                hidden: ws.state != SheetState::Visible,
                color: self.rgb(&ws.color),
                id: ws.sheet_id,
            })
            .collect()
    }

    /// Adds an empty sheet after `after` and returns its index.
    pub fn add_sheet(&mut self, after: u32) -> Result<u32> {
        self.grouped(|e| {
            e.user.new_sheet().map_err(EngineError::Engine)?;
            let last = e.sheet_count() as u32 - 1;
            let to = (after + 1).min(last);
            e.user.move_sheet(last, to).map_err(EngineError::Engine)?;
            Ok(to)
        })
    }

    /// Deletes a sheet. Formulas pointing to it become #REF! (undo restores them).
    pub fn delete_sheet(&mut self, sheet: u32) -> Result<()> {
        let visible = self.sheets().iter().filter(|s| !s.hidden).count();
        let hidden = self.sheets().get(sheet as usize).is_some_and(|s| s.hidden);
        if visible <= 1 && !hidden {
            return Err(EngineError::Engine(
                "không thể xoá sheet duy nhất đang hiện".into(),
            ));
        }
        self.user
            .delete_sheet_keeping_refs(sheet)
            .map_err(EngineError::Engine)?;
        self.structure_changed();
        Ok(())
    }

    /// Renames a sheet; formulas that refer to it follow the new name.
    pub fn rename_sheet(&mut self, sheet: u32, name: &str) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EngineError::Engine("tên sheet không được để trống".into()));
        }
        self.user.rename_sheet(sheet, name).map_err(EngineError::Engine)?;
        self.structure_changed();
        Ok(())
    }

    pub fn move_sheet(&mut self, from: u32, to: u32) -> Result<()> {
        self.user.move_sheet(from, to).map_err(EngineError::Engine)?;
        self.structure_changed();
        Ok(())
    }

    /// Hides or shows a sheet. The last visible sheet cannot be hidden.
    pub fn set_sheet_hidden(&mut self, sheet: u32, hidden: bool) -> Result<()> {
        if hidden {
            let visible = self.sheets().iter().filter(|s| !s.hidden).count();
            if visible <= 1 {
                return Err(EngineError::Engine("phải còn ít nhất một sheet hiện".into()));
            }
            self.user.hide_sheet(sheet)
        } else {
            self.user.unhide_sheet(sheet)
        }
        .map_err(EngineError::Engine)
    }

    /// Sets the tab colour ("#RRGGBB"), or removes it with None.
    pub fn set_sheet_color(&mut self, sheet: u32, color: Option<&str>) -> Result<()> {
        let color = match color {
            Some(hex) => Color::from_rgb(&format!("#{}", hex.trim_start_matches('#').to_uppercase()))
                .map_err(EngineError::Engine)?,
            None => Color::None,
        };
        self.user
            .set_sheet_color(sheet, &color)
            .map_err(EngineError::Engine)
    }

    /// How many formulas in other sheets (or defined names) refer to `sheet`,
    /// to warn before deleting it.
    pub fn sheet_references(&self, sheet: u32) -> Result<usize> {
        let sheets = self.sheets();
        let name = &sheets
            .get(sheet as usize)
            .ok_or_else(|| EngineError::Engine("không có sheet này".into()))?
            .name;
        let quoted = format!("'{}'!", name.replace('\'', "''")).to_lowercase();
        let plain = format!("{name}!").to_lowercase();
        let refers = |f: &str| {
            let f = f.to_lowercase();
            f.contains(&quoted)
                || f.match_indices(&plain).any(|(i, _)| {
                    // The name must not be the end of a longer name (e.g. "Sổ1!" in "BSổ1!").
                    f[..i]
                        .chars()
                        .next_back()
                        .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
                })
        };
        let mut count = 0;
        for (index, ws) in self.model().workbook.worksheets.iter().enumerate() {
            if index as u32 == sheet {
                continue;
            }
            for (row, col, cell) in ws.sheet_data.cells() {
                if !cell.has_formula() {
                    continue;
                }
                if let Ok(Some(f)) = self.model().get_cell_formula(index as u32, row, col) {
                    if refers(&f) {
                        count += 1;
                    }
                }
            }
        }
        count += self
            .user
            .get_defined_name_list()
            .iter()
            .filter(|(_, _, formula)| refers(formula))
            .count();
        Ok(count)
    }
}
