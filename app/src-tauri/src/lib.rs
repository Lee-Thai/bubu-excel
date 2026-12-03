//! Bubu Excel's Tauri app.

mod ask;
mod commands;
mod format_cmds;
mod save_file;
mod state;
mod workbook_file;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = state::AppState::new().expect("không tạo được workbook mới");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .invoke_handler(handlers())
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}

#[cfg(debug_assertions)]
fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::sheet_list,
        commands::get_range,
        commands::get_cell_input,
        commands::set_cell,
        commands::clear_ranges,
        commands::selection_stats,
        workbook_file::open_workbook,
        save_file::save_workbook,
        save_file::save_workbook_as,
        ask::ask_confirm,
        format_cmds::sheet_layout,
        format_cmds::cell_style,
        format_cmds::apply_style,
        format_cmds::merge_loses_data,
        format_cmds::merge_cells,
        format_cmds::unmerge_cells,
        format_cmds::set_col_width,
        format_cmds::set_row_height,
        format_cmds::format_preview,
        commands::debug_fill_rows,
    ]
}

#[cfg(not(debug_assertions))]
fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::sheet_list,
        commands::get_range,
        commands::get_cell_input,
        commands::set_cell,
        commands::clear_ranges,
        commands::selection_stats,
        workbook_file::open_workbook,
        save_file::save_workbook,
        save_file::save_workbook_as,
        ask::ask_confirm,
        format_cmds::sheet_layout,
        format_cmds::cell_style,
        format_cmds::apply_style,
        format_cmds::merge_loses_data,
        format_cmds::merge_cells,
        format_cmds::unmerge_cells,
        format_cmds::set_col_width,
        format_cmds::set_row_height,
        format_cmds::format_preview,
    ]
}
