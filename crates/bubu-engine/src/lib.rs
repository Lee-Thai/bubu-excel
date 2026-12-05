//! bubu-engine: wraps IronCalc behind our own API so the engine can be replaced later
//! (see docs/decisions/0002-ironcalc-engine.md).

mod clipboard;
mod cond_format;
mod deps;
mod display;
mod filter;
mod find;
mod history;
mod import;
mod layout;
mod lookup_misses;
mod print;
pub mod print_names;
mod problem;
mod range;
mod save;
mod sheets;
mod sort;
mod spill;
mod sqref;
mod structure;
mod style;
mod validation;
mod verify;

pub use clipboard::{Copied, PasteMode};
pub use display::{format_display, CellDisplay, FILL_MARK};
pub use filter::{AutoFilter, FilterValue};
pub use find::{FindOptions, Replaced};
pub use import::{ImportCell, ImportReport, ImportSheet};
pub use layout::{AxisSize, SheetLayout, DEFAULT_COLUMN_WIDTH, DEFAULT_ROW_HEIGHT};
pub use problem::FormulaProblem;
pub use range::RangeStats;
pub use sheets::SheetInfo;
pub use sort::SortBy;
pub use structure::Axis;
pub use validation::ListItem;
pub use verify::{Mismatch, SavedValues};

use std::path::Path;

use bubu_model::{CellAddr, CellValue, ErrorKind};
use deps::{DepGraph, Pos};
use ironcalc::base::cell::CellValue as IcValue;
use ironcalc::base::expressions::types::CellReferenceIndex;
use ironcalc::base::types::CellType;
use ironcalc::base::{Model, UserModel};

pub(crate) const LOCALE: &str = "en";
pub(crate) const LANGUAGE: &str = "en";
pub(crate) const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("không đọc được file: {0}")]
    Load(String),
    #[error("lỗi engine: {0}")]
    Engine(String),
    #[error("không lưu được file: {0}")]
    Save(String),
}

pub type Result<T> = std::result::Result<T, EngineError>;

/// A workbook open in the engine.
pub struct Engine {
    /// IronCalc's model plus its undo history. Automatic evaluation is paused:
    /// we recalculate incrementally ourselves (see `recalculate_changed`).
    user: UserModel<'static>,
    /// Dependency graph; None when formulas changed and it must be rebuilt.
    graph: Option<DepGraph>,
    /// Cells edited since the last recalculation.
    changed: Vec<Pos>,
    /// Rows, columns or sheets changed: the next recalculation must be a full one.
    full: bool,
    /// The cells last copied or cut in this app.
    held: Option<clipboard::Held>,
    /// Sheet names in the file last opened or saved, by sheet id (sheets may be renamed since).
    origin_names: std::collections::HashMap<u32, String>,
    /// AutoFilter of each sheet, by sheet id.
    filters: std::collections::HashMap<u32, filter::AutoFilter>,
    /// Filter changes by undo tag (see filter.rs).
    filter_steps: std::collections::HashMap<u64, filter::FilterStep>,
    next_tag: u64,
    /// Conditional formatting rules changed since they were last applied.
    cf_stale: bool,
    /// Data validation rules of each sheet, by sheet id (validation.rs).
    validations: std::collections::HashMap<u32, Vec<bubu_model::Validation>>,
    /// Validation changes by undo tag.
    validation_steps: std::collections::HashMap<u64, validation::ValidationStep>,
    /// Page setup, print area and titles of each sheet (print.rs).
    print: print::PrintSettings,
}

/// Outcome of one recalculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recalc {
    /// No cell changed.
    Nothing,
    /// Only this many formula cells were recalculated.
    Partial(usize),
    /// Had to recalculate everything (e.g. the workbook has dynamic arrays).
    Full,
}

impl Engine {
    pub fn new_empty() -> Result<Self> {
        let model = Model::new_empty("Book1", LOCALE, TIMEZONE, LANGUAGE).map_err(EngineError::Engine)?;
        Ok(Self::wrap(model))
    }

    pub fn open_xlsx(path: &Path) -> Result<Self> {
        let path = path
            .to_str()
            .ok_or_else(|| EngineError::Load("đường dẫn không hợp lệ".into()))?;
        let model = ironcalc::import::load_from_xlsx(path, LOCALE, TIMEZONE, LANGUAGE)
            .map_err(|e| EngineError::Load(e.to_string()))?;
        Ok(Self::wrap(model))
    }

    pub(crate) fn wrap(model: Model<'static>) -> Self {
        let mut user = UserModel::from_model(model);
        user.pause_evaluation();
        user.set_history_limit(history::MAX_UNDO_STEPS);
        let mut engine = Self {
            user,
            graph: None,
            changed: Vec::new(),
            full: false,
            held: None,
            origin_names: Default::default(),
            filters: Default::default(),
            filter_steps: Default::default(),
            next_tag: 0,
            cf_stale: false,
            validations: Default::default(),
            validation_steps: Default::default(),
            print: Default::default(),
        };
        engine.remember_sheet_names();
        engine
    }

    /// Name the sheet had in the file last opened or saved; None for a sheet added since.
    pub fn original_sheet_name(&self, id: u32) -> Option<&str> {
        self.origin_names.get(&id).map(String::as_str)
    }

    /// Call after saving: the saved file becomes the original.
    pub fn remember_sheet_names(&mut self) {
        self.origin_names = self.sheets().into_iter().map(|s| (s.id, s.name)).collect();
    }

    pub(crate) fn model(&self) -> &Model<'_> {
        self.user.get_model()
    }

    /// The model for edits that are deliberately not part of the undo history.
    pub(crate) fn model_mut(&mut self) -> &mut Model<'static> {
        self.user.get_model_mut()
    }

    /// Recalculates the whole workbook.
    pub fn recalculate(&mut self) {
        self.user.evaluate();
        self.changed.clear();
        self.full = false;
        self.cf_stale = false;
    }

    /// Recalculates only the cells affected by edits since the last recalculation.
    pub fn recalculate_changed(&mut self) -> Recalc {
        // Diffs kept for syncing remote models are never used: drop them.
        self.user.clear_send_queue();
        if self.full {
            self.graph = None;
            self.recalculate();
            return Recalc::Full;
        }
        if self.changed.is_empty() {
            if self.cf_stale {
                self.refresh_conditional_formats();
            }
            return Recalc::Nothing;
        }
        let graph = self
            .graph
            .get_or_insert_with(|| DepGraph::build(self.user.get_model()));
        let dirty: Vec<CellReferenceIndex> = graph
            .dirty(&self.changed)
            .into_iter()
            .map(|(sheet, row, column)| CellReferenceIndex { sheet, row, column })
            .collect();
        self.changed.clear();
        if self.user.get_model_mut().evaluate_cells(&dirty) {
            // A partial pass leaves conditional formatting as it was.
            self.refresh_conditional_formats();
            Recalc::Partial(dirty.len())
        } else {
            self.cf_stale = false;
            Recalc::Full
        }
    }

    /// Number of formula cells in the dependency graph (rebuilt if needed).
    pub fn formula_count(&mut self) -> usize {
        self.graph
            .get_or_insert_with(|| DepGraph::build(self.user.get_model()))
            .formula_count()
    }

    /// Records a changed cell; if a formula was added or removed the graph must be rebuilt.
    pub(crate) fn note_change(&mut self, addr: CellAddr, formula_touched: bool) {
        if formula_touched {
            self.graph = None;
        }
        self.changed.push((addr.sheet, addr.row as i32, addr.col as i32));
    }

    fn has_formula(&self, addr: CellAddr) -> bool {
        matches!(self.formula(addr), Ok(Some(_)))
    }

    pub fn sheet_count(&self) -> usize {
        self.model().get_worksheets_properties().len()
    }

    pub fn sheet_names(&self) -> Vec<String> {
        self.model()
            .get_worksheets_properties()
            .into_iter()
            .map(|p| p.name)
            .collect()
    }

    /// Which sheets are hidden (hidden or veryHidden in xlsx), in sheet order.
    pub fn sheet_hidden(&self) -> Vec<bool> {
        self.model()
            .get_worksheets_properties()
            .into_iter()
            .map(|p| p.state != "visible")
            .collect()
    }

    /// Every cell with data or formatting, ordered by sheet, row, column.
    pub fn cells(&self) -> Vec<CellAddr> {
        self.model()
            .get_all_cells()
            .into_iter()
            .filter(|c| c.row > 0 && c.column > 0)
            .map(|c| CellAddr::new(c.index, c.row as u32, c.column as u32))
            .collect()
    }

    /// Input as if the user typed into the cell (number, text, or a formula starting with "=").
    pub fn set_input(&mut self, addr: CellAddr, input: &str) -> Result<()> {
        let had_formula = self.has_formula(addr);
        self.user
            .set_user_input(addr.sheet, addr.row as i32, addr.col as i32, input)
            .map_err(EngineError::Engine)?;
        let touched = had_formula || self.has_formula(addr);
        self.note_change(addr, touched);
        Ok(())
    }

    pub fn value(&self, addr: CellAddr) -> Result<CellValue> {
        let v = self
            .model()
            .get_cell_value_by_index(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)?;
        Ok(match v {
            IcValue::None => CellValue::Empty,
            IcValue::Number(n) => CellValue::Number(n),
            IcValue::Boolean(b) => CellValue::Bool(b),
            // IronCalc returns errors as strings; use the cell type to tell them from the text "#N/A".
            IcValue::String(s) => match (self.is_error_cell(addr)?, ErrorKind::from_code(&s)) {
                (true, Some(kind)) => CellValue::Error(kind),
                (true, None) => CellValue::Error(ErrorKind::Error),
                (false, _) => CellValue::Text(s),
            },
        })
    }

    fn is_error_cell(&self, addr: CellAddr) -> Result<bool> {
        let t = self
            .model()
            .get_cell_type(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)?;
        Ok(matches!(t, CellType::ErrorValue))
    }

    /// The cell's formula (with a leading "="), or None if the cell has no formula.
    pub fn formula(&self, addr: CellAddr) -> Result<Option<String>> {
        self.model()
            .get_cell_formula(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)
    }

    /// Whether IronCalc knows function `name`. Unknown functions give #NAME?, known ones do not.
    pub fn supports_function(name: &str) -> bool {
        let Ok(mut probe) = Engine::new_empty() else {
            return false;
        };
        let addr = CellAddr::new(0, 1, 1);
        if probe.set_input(addr, &format!("={name}()")).is_err() {
            return false;
        }
        probe.recalculate();
        !matches!(probe.value(addr), Ok(CellValue::Error(ErrorKind::Name)))
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_clipboard;
#[cfg(test)]
mod tests_cond;
#[cfg(test)]
mod tests_find;
#[cfg(test)]
mod tests_format;
#[cfg(test)]
mod tests_history;
#[cfg(test)]
mod tests_index;
#[cfg(test)]
mod tests_problem;
#[cfg(test)]
mod tests_recalc;
#[cfg(test)]
mod tests_sheets;
#[cfg(test)]
mod tests_sort;
#[cfg(test)]
mod tests_spill;
#[cfg(test)]
mod tests_structure;
#[cfg(test)]
mod tests_validation;
