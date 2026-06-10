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
    // Try diskutil first — matches macOS "储存空间" panel exactly.
    if let Some(info) = disk_info_via_diskutil() {
        return Ok(info);
    }
    // Fallback: df -k /
    disk_info_via_df()
}

fn disk_info_via_diskutil() -> Option<DiskInfo> {
    let output = std::process::Command::new("diskutil")
        .args(["info", "/"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut total_bytes: u64 = 0;
    let mut available_bytes: u64 = 0;

    for line in stdout.lines() {
        if line.contains("Container Total Space") || line.contains("Disk Size") {
            if total_bytes == 0 {
                if let Some(b) = parse_diskutil_bytes(line) {
                    total_bytes = b;
                }
            }
        } else if line.contains("Container Free Space") || line.contains("Volume Free Space") {
            if available_bytes == 0 {
                if let Some(b) = parse_diskutil_bytes(line) {
                    available_bytes = b;
                }
            }
        }
    }

    if total_bytes == 0 {
        return None;
    }

    Some(DiskInfo {
        total_bytes,
        used_bytes: total_bytes.saturating_sub(available_bytes),
        available_bytes,
    })
}

fn disk_info_via_df() -> Result<DiskInfo, String> {
    let output = std::process::Command::new("df")
        .args(["-k", "/"])
        .output()
        .map_err(|e| e.to_string())?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.lines().nth(1).ok_or("df parse error")?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 4 {
        return Err("df parse error: not enough columns".into());
    }

    let total_kb: u64 = parts[1].parse().unwrap_or(0);
    let used_kb: u64 = parts[2].parse().unwrap_or(0);
    let avail_kb: u64 = parts[3].parse().unwrap_or(0);

    Ok(DiskInfo {
        total_bytes: total_kb * 1024,
        used_bytes: used_kb * 1024,
        available_bytes: avail_kb * 1024,
    })
}

/// Parse bytes from diskutil output line like:
/// "   Container Total Space:  494.4 GB (494384795648 Bytes) ..."
fn parse_diskutil_bytes(line: &str) -> Option<u64> {
    let start = line.find('(')?;
    let rest = &line[start + 1..];
    let end = rest.find(" Bytes")?;
    // Strip commas in case locale formats numbers like "494,384,795,648"
    let num_str = rest[..end].trim().replace(',', "");
    num_str.parse().ok()
}
