use crate::categories::all_categories;
use crate::types::{DiskInfo, ScanSummary};
use tauri::{AppHandle, Emitter};
use tokio::task::JoinSet;

#[tauri::command]
pub async fn scan_all(app: AppHandle) -> Result<ScanSummary, String> {
    let categories = all_categories();
    let mut join_set = JoinSet::new();

    for cat in categories {
        if !cat.is_available() {
            continue;
        }
        let app_clone = app.clone();

        join_set.spawn(tokio::task::spawn_blocking(move || {
            let progress = cat.scan();
            let _ = app_clone.emit("scan_progress", &progress);
            Some(progress)
        }));
    }

    let mut results = vec![];
    while let Some(res) = join_set.join_next().await {
        if let Ok(Ok(Some(progress))) = res {
            results.push(progress);
        }
    }

    let total_size_bytes = results.iter().map(|r| r.size_bytes).sum();
    let summary = ScanSummary {
        total_size_bytes,
        results: results.clone(),
    };
    let _ = app.emit("scan_complete", &summary);

    Ok(summary)
}

#[tauri::command]
pub fn get_disk_info() -> Result<DiskInfo, String> {
    // Use diskutil to match macOS "储存空间" panel (Container layer, not APFS volume).
    let output = std::process::Command::new("diskutil")
        .args(["info", "/"])
        .output()
        .map_err(|e| e.to_string())?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut total_bytes: u64 = 0;
    let mut available_bytes: u64 = 0;

    for line in stdout.lines() {
        if line.contains("Container Total Space") {
            if let Some(b) = parse_diskutil_bytes(line) {
                total_bytes = b;
            }
        } else if line.contains("Container Free Space") {
            if let Some(b) = parse_diskutil_bytes(line) {
                available_bytes = b;
            }
        }
    }

    if total_bytes == 0 {
        return Err("diskutil parse error: Container Total Space not found".into());
    }

    Ok(DiskInfo {
        total_bytes,
        used_bytes: total_bytes.saturating_sub(available_bytes),
        available_bytes,
    })
}

/// Parse bytes from diskutil output line like:
/// "   Container Total Space:  494.4 GB (494384795648 Bytes) ..."
fn parse_diskutil_bytes(line: &str) -> Option<u64> {
    let start = line.find('(')?;
    let rest = &line[start + 1..];
    let end = rest.find(" Bytes")?;
    rest[..end].trim().parse().ok()
}
