//! Saving: engine output, plus the settings IronCalc drops (copied from the
//! original file), written to a temporary file next to the target and renamed
//! over it, so a failed save never leaves a half-written file behind.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use bubu_engine::print_names::{format_print_area, format_print_titles};
use bubu_engine::Engine;

use crate::autofilter::filter_plan;
use crate::restore::restore_dropped;
use crate::sheet_plan::SheetPlan;

/// What a save did besides writing the cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveReport {
    /// Settings from the original file (autofilter, print setup...) were put back.
    pub restored: bool,
}

/// The temporary file used while saving `target` (same folder, hidden name).
fn temp_path(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    target.with_file_name(format!(".~{name}.saving"))
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = temp_path(target);
    let result = (|| {
        let mut file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&tmp, target).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// Saves `engine` to `target`. `original` is the file the workbook was opened
/// from (may equal `target`); settings IronCalc does not keep are copied from it.
pub fn save_workbook(engine: &Engine, original: Option<&Path>, target: &Path) -> Result<SaveReport, String> {
    let mut bytes = engine.xlsx_bytes().map_err(|e| e.to_string())?;
    let plans: Vec<SheetPlan> = engine
        .sheets()
        .into_iter()
        .enumerate()
        .map(|(i, s)| SheetPlan {
            original: engine.original_sheet_name(s.id).map(str::to_string),
            auto_filter: filter_plan(engine, i as u32),
            validations: engine.validations(i as u32),
            page: engine
                .page_setup_edited(i as u32)
                .then(|| engine.page_setup(i as u32).ok())
                .flatten(),
            print_area: engine
                .print_areas(i as u32)
                .ok()
                .and_then(|a| format_print_area(&s.name, &a)),
            print_titles: engine
                .print_titles(i as u32)
                .ok()
                .and_then(|t| format_print_titles(&s.name, &t)),
            name: s.name,
            tab_color: s.color,
        })
        .collect();
    let orig = original.and_then(|p| fs::read(p).ok());
    let mut restored = false;
    // If the original cannot be read as xlsx, put back nothing from it (the engine output is still valid).
    if let Some(b) = orig
        .as_deref()
        .and_then(|o| restore_dropped(Some(o), &bytes, &plans).ok())
    {
        bytes = b;
        restored = true;
    } else if let Ok(b) = restore_dropped(None, &bytes, &plans) {
        bytes = b;
    }
    write_atomic(target, &bytes)?;
    Ok(SaveReport { restored })
}
