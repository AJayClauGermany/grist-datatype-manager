//! Commands for documents in files. They wait for the disk, so none runs on the main thread.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri can only pass values that it has read, not references to them"
)]

use std::path::PathBuf;

use app_core::{Change, Document};
use app_grist::{OpenError, SaveError, Saved};
use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt as _, FilePath};

/// Lets someone choose a document. None if they changed their mind.
#[tauri::command(async)]
pub(crate) fn document_choose(app: AppHandle) -> Option<PathBuf> {
    let dialog = app.dialog().file().add_filter("Grist", &["grist"]);
    dialog.blocking_pick_file().map(FilePath::into_path)?.ok()
}

#[tauri::command(async)]
pub(crate) fn document_read(path: PathBuf) -> Result<Document, OpenError> {
    app_grist::read(&path)
}

#[tauri::command(async)]
pub(crate) fn document_save(path: PathBuf, changes: Vec<Change>) -> Result<Saved, SaveError> {
    app_grist::save(&path, &changes)
}
