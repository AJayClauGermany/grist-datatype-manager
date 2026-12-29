//! Commands callable from the frontend. Keep them to one line that delegates to `app-core`.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri can only pass values that it has read, not references to them"
)]

use app_core::{About, Change, ChangeError, Comparison, Document, Review, TablePair};

#[tauri::command]
pub(crate) fn about() -> About {
    app_core::about()
}

#[tauri::command(async)]
pub(crate) fn review(document: Document, changes: Vec<Change>) -> Result<Review, ChangeError> {
    app_core::review(&document, &changes)
}

#[tauri::command]
pub(crate) fn amend(changes: Vec<Change>, change: Change) -> Vec<Change> {
    app_core::amend(changes, change)
}

#[tauri::command(async)]
pub(crate) fn compare(
    document: Document,
    changes: Vec<Change>,
    other: Option<Document>,
    tables: Option<TablePair>,
) -> Result<Comparison, ChangeError> {
    app_core::compare(&document, &changes, other.as_ref(), tables.as_ref())
}
