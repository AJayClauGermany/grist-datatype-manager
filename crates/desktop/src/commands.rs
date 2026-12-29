//! Commands callable from the frontend. Keep them to one line that delegates to `app-core`.

use app_core::About;

#[tauri::command]
pub(crate) fn about() -> About {
    app_core::about()
}
