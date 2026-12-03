//! App state: the open workbook, kept in a Mutex shared by the Tauri commands.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

use bubu_engine::Engine;
use bubu_xlsx::SheetDefaults;

pub struct AppState {
    pub engine: Mutex<Engine>,
    /// The open file (None for a new workbook).
    pub file: Mutex<Option<PathBuf>>,
    /// Default column width/row height of each sheet of the open file, by sheet id
    /// (stays right when sheets are added, deleted, moved or renamed).
    pub defaults: Mutex<HashMap<u32, SheetDefaults>>,
    /// Bumped on every file open or cell edit. A background recalculation may only
    /// replace the workbook if this number has not changed since it started.
    pub generation: AtomicU64,
    /// Changed since the last open or save.
    pub dirty: AtomicBool,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        let engine = Engine::new_empty().map_err(|e| e.to_string())?;
        Ok(Self {
            engine: Mutex::new(engine),
            file: Mutex::new(None),
            defaults: Mutex::new(HashMap::new()),
            generation: AtomicU64::new(0),
            dirty: AtomicBool::new(false),
        })
    }

    pub fn bump(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn current(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    pub fn set_dirty(&self, dirty: bool) {
        self.dirty.store(dirty, Ordering::SeqCst);
    }

    pub fn sheet_defaults(&self, sheet_id: u32) -> SheetDefaults {
        self.defaults
            .lock()
            .ok()
            .and_then(|d| d.get(&sheet_id).copied())
            .unwrap_or_default()
    }
}
