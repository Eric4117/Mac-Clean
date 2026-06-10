// placeholder - will be implemented in Task 8
use crate::types::{CleanRequest, CleanResult};

#[tauri::command]
pub fn clean_selected(_request: CleanRequest) -> CleanResult {
    CleanResult {
        cleaned_size_bytes: 0,
        cleaned_count: 0,
        skipped: vec![],
        errors: vec![],
    }
}
