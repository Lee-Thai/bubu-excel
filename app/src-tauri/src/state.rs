//! Trạng thái app: workbook đang mở, giữ trong Mutex để các lệnh Tauri dùng chung.

use std::sync::Mutex;

use bubu_engine::Engine;

pub struct AppState {
    pub engine: Mutex<Engine>,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        let engine = Engine::new_empty().map_err(|e| e.to_string())?;
        Ok(Self {
            engine: Mutex::new(engine),
        })
    }
}
