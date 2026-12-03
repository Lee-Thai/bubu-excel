//! Saving: engine output, plus the settings IronCalc drops (copied from the
//! original file), written to a temporary file next to the target and renamed
//! over it, so a failed save never leaves a half-written file behind.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use bubu_engine::Engine;

use crate::restore::restore_dropped;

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
    let mut restored = false;
    if let Some(orig) = original.and_then(|p| fs::read(p).ok()) {
        // If the original cannot be read as xlsx, the plain engine output is still a valid file.
        if let Ok(b) = restore_dropped(&orig, &bytes) {
            bytes = b;
            restored = true;
        }
    }
    write_atomic(target, &bytes)?;
    Ok(SaveReport { restored })
}
