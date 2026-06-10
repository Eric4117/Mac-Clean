// placeholder - will be implemented in Task 7
use crate::types::{DiskInfo, ScanSummary};
use tauri::AppHandle;

#[tauri::command]
pub async fn scan_all(_app: AppHandle) -> Result<ScanSummary, String> {
    Ok(ScanSummary {
        total_size_bytes: 0,
        results: vec![],
    })
}

#[tauri::command]
pub fn get_disk_info() -> Result<DiskInfo, String> {
    Ok(DiskInfo {
        total_bytes: 0,
        used_bytes: 0,
        available_bytes: 0,
    })
}
