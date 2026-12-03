//! Copy/cut/paste through the system clipboard (tauri-plugin-clipboard-manager).
//! Copying writes HTML and plain text; pasting reads the text. See docs/decisions/0010-clipboard.md.

use bubu_engine::PasteMode;
use serde::Deserialize;
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::commands::{edit_engine, with_engine, CmdResult, RangeArg};
use crate::format_cmds::RangeView;
use crate::state::AppState;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum PasteModeArg {
    All,
    Values,
    Formulas,
    Formats,
}

impl From<PasteModeArg> for PasteMode {
    fn from(m: PasteModeArg) -> Self {
        match m {
            PasteModeArg::All => PasteMode::All,
            PasteModeArg::Values => PasteMode::Values,
            PasteModeArg::Formulas => PasteMode::Formulas,
            PasteModeArg::Formats => PasteMode::Formats,
        }
    }
}

/// Copies (or cuts) the range to the system clipboard.
#[tauri::command(async)]
pub fn copy_range(
    app: AppHandle,
    state: State<'_, AppState>,
    sheet: u32,
    range: RangeArg,
    cut: bool,
) -> CmdResult<()> {
    let copied = with_engine(&state, |e| {
        e.copy(&range.to_range(sheet), cut).map_err(|err| err.to_string())
    })?;
    app.clipboard()
        .write_html(copied.html, Some(copied.text))
        .map_err(|e| e.to_string())
}

/// Pastes the clipboard at the range. Returns the pasted range (to select it), or None.
#[tauri::command(async)]
pub fn paste_range(
    app: AppHandle,
    state: State<'_, AppState>,
    sheet: u32,
    range: RangeArg,
    mode: PasteModeArg,
) -> CmdResult<Option<RangeView>> {
    // An empty or non-text clipboard (e.g. an image) pastes nothing.
    let text = app.clipboard().read_text().unwrap_or_default();
    let mut pasted = None;
    edit_engine(&state, |e| {
        pasted = e
            .paste(&range.to_range(sheet), &text, mode.into())
            .map_err(|err| err.to_string())?;
        Ok(())
    })?;
    Ok(pasted.as_ref().map(RangeView::from))
}

/// Fill handle: fills `target` from `source`.
#[tauri::command(async)]
pub fn auto_fill(
    state: State<'_, AppState>,
    sheet: u32,
    source: RangeArg,
    target: RangeArg,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.auto_fill(&source.to_range(sheet), &target.to_range(sheet))
            .map_err(|err| err.to_string())
    })
}

/// Forgets the copied cells (Esc clears the marching ants).
#[tauri::command(async)]
pub fn forget_copy(state: State<'_, AppState>) -> CmdResult<()> {
    with_engine(&state, |e| {
        e.forget_copy();
        Ok(())
    })
}
