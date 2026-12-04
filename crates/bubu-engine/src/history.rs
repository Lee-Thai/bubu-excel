//! Undo/redo. Every edit goes through IronCalc's UserModel, which records it
//! (see docs/decisions/0009-undo-and-user-model.md).

use bubu_model::CellAddr;
use ironcalc::base::HistoryEffect;

use crate::{Engine, EngineError, Result};

/// Undo steps kept; older ones are dropped.
pub(crate) const MAX_UNDO_STEPS: usize = 200;

impl Engine {
    pub fn can_undo(&self) -> bool {
        self.user.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.user.can_redo()
    }

    /// Undoes the last step. Returns false if there was nothing to undo.
    /// Call `recalculate_changed` afterwards, like after any edit.
    pub fn undo(&mut self) -> Result<bool> {
        let Some(effect) = self.user.undo_effect() else {
            return Ok(false);
        };
        let before = self.formula_cells(&effect);
        self.user.undo().map_err(EngineError::Engine)?;
        self.replay_filter_tags(&effect.tags, true);
        self.replay_validation_tags(&effect.tags, true);
        self.note_effect(&effect, before);
        Ok(true)
    }

    /// Redoes the last undone step. Returns false if there was nothing to redo.
    pub fn redo(&mut self) -> Result<bool> {
        let Some(effect) = self.user.redo_effect() else {
            return Ok(false);
        };
        let before = self.formula_cells(&effect);
        self.user.redo().map_err(EngineError::Engine)?;
        self.replay_filter_tags(&effect.tags, false);
        self.replay_validation_tags(&effect.tags, false);
        self.note_effect(&effect, before);
        Ok(true)
    }

    /// Runs `f` so that all the edits it makes form a single undo step.
    pub fn grouped<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.user.begin_group();
        let out = f(self);
        self.user.end_group();
        out
    }

    fn formula_cells(&self, effect: &HistoryEffect) -> bool {
        effect
            .cells
            .iter()
            .any(|&(s, r, c)| r > 0 && c > 0 && self.has_formula(CellAddr::new(s, r as u32, c as u32)))
    }

    fn note_effect(&mut self, effect: &HistoryEffect, had_formula: bool) {
        if effect.structural {
            self.full = true;
            self.graph = None;
            return;
        }
        let touched = had_formula || self.formula_cells(effect);
        for &(s, r, c) in &effect.cells {
            if r > 0 && c > 0 {
                self.note_change(CellAddr::new(s, r as u32, c as u32), touched);
            }
        }
    }
}
