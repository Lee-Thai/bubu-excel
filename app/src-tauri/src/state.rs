//! App state: the open workbook, kept in a Mutex shared by the Tauri commands.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use bubu_engine::Engine;

pub struct AppState {
    pub engine: Mutex<Engine>,
    /// The open file (None for a new workbook).
    pub file: Mutex<Option<PathBuf>>,
    /// Bumped on every file open or cell edit. A background recalculation may only
    /// replace the workbook if this number has not changed since it started.
    pub generation: AtomicU64,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        let engine = Engine::new_empty().map_err(|e| e.to_string())?;
        Ok(Self {
            engine: Mutex::new(engine),
            file: Mutex::new(None),
            generation: AtomicU64::new(0),
        })
    }

    pub fn bump(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn current(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}
