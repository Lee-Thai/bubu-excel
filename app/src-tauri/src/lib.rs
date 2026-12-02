//! Lệnh Tauri của Bubu Excel. Sprint 0: app trống, chưa có lệnh nào.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
