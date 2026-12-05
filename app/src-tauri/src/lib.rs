//! Bubu Excel's Tauri app.

mod ask;
mod clip_cmds;
mod close;
mod commands;
mod data_cmds;
mod edit_cmds;
mod file_assoc;
mod find_cmds;
mod format_cmds;
mod print_cmds;
mod rules_cmds;
mod save_file;
mod sheet_cmds;
mod state;
mod struct_cmds;
mod workbook_file;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = state::AppState::new().expect("không tạo được workbook mới");
    // PDFs left by a previous run that did not quit normally.
    print_cmds::clear_print_dir();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(state)
        .manage(file_assoc::from_command_line())
        .setup(|app| Ok(close::setup(app)?))
        .on_window_event(close::on_window_event)
        .invoke_handler(handlers())
        .build(tauri::generate_context!())
        .expect("không khởi động được ứng dụng")
        .run(|_app, _event| {
            if let tauri::RunEvent::Exit = &_event {
                print_cmds::clear_print_dir();
            }
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            if let tauri::RunEvent::Opened { urls } = &_event {
                file_assoc::opened(_app, urls);
            }
        });
}

/// Commands of every build; debug builds add test-only ones.
macro_rules! handlers_with {
    ($($extra:path),*) => {
        tauri::generate_handler![
            commands::sheet_list,
            commands::get_range,
            commands::get_cell_input,
            commands::get_spill_formula,
            commands::set_cell,
            commands::clear_ranges,
            commands::selection_stats,
            workbook_file::open_workbook,
            workbook_file::open_workbook_at,
            file_assoc::take_pending_open,
            save_file::save_workbook,
            save_file::save_workbook_as,
            ask::ask_confirm,
            close::quit_app,
            format_cmds::sheet_layout,
            format_cmds::cell_style,
            format_cmds::apply_style,
            format_cmds::merge_loses_data,
            format_cmds::merge_cells,
            format_cmds::unmerge_cells,
            format_cmds::set_col_width,
            format_cmds::set_row_height,
            format_cmds::format_preview,
            edit_cmds::history_state,
            edit_cmds::undo,
            edit_cmds::redo,
            clip_cmds::copy_range,
            clip_cmds::paste_range,
            clip_cmds::forget_copy,
            clip_cmds::auto_fill,
            struct_cmds::insert_cells,
            struct_cmds::delete_cells,
            struct_cmds::set_hidden,
            struct_cmds::set_frozen,
            sheet_cmds::add_sheet,
            sheet_cmds::sheet_references,
            sheet_cmds::delete_sheet,
            sheet_cmds::rename_sheet,
            sheet_cmds::move_sheet,
            sheet_cmds::set_sheet_hidden,
            sheet_cmds::set_sheet_color,
            data_cmds::sort_range,
            data_cmds::toggle_filter,
            data_cmds::auto_filter,
            data_cmds::filter_values,
            data_cmds::filter_column,
            rules_cmds::cond_formats,
            rules_cmds::add_cond_format,
            rules_cmds::delete_cond_format,
            rules_cmds::validations,
            rules_cmds::validation_at,
            rules_cmds::set_validation,
            rules_cmds::validation_list,
            rules_cmds::lookup_misses,
            find_cmds::find_cells,
            find_cmds::replace_cells,
            print_cmds::get_page_setup,
            print_cmds::set_page_setup,
            print_cmds::insert_page_break,
            print_cmds::remove_page_break,
            print_cmds::page_count,
            print_cmds::preview_page_count,
            print_cmds::export_pdf,
            print_cmds::export_csv,
            print_cmds::print_sheet,
            $($extra),*
        ]
    };
}

#[cfg(debug_assertions)]
fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    handlers_with![commands::debug_fill_rows]
}

#[cfg(not(debug_assertions))]
fn handlers() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    handlers_with![]
}
