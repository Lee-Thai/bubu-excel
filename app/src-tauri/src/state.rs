//! Trạng thái app: workbook đang mở, giữ trong Mutex để các lệnh Tauri dùng chung.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use bubu_engine::Engine;

pub struct AppState {
    pub engine: Mutex<Engine>,
    /// File đang mở (None nếu là bảng tính mới).
    pub file: Mutex<Option<PathBuf>>,
    /// Tăng mỗi khi mở file hoặc sửa ô. Bản tính lại chạy nền chỉ được thay
    /// workbook nếu số này chưa đổi từ lúc nó bắt đầu.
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
