use crate::categories::all_categories;
use crate::types::{DiskInfo, PathEntry, ScanProgress, ScanSummary};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// Hard ceiling for the whole scan. If exceeded, we emit whatever finished
/// and mark the rest as 0 so the UI never stays stuck on "扫描中".
const SCAN_DEADLINE_SECS: u64 = 25;

/// Max concurrent `du` processes. Too many → SSD thrash → everything stalls.
const MAX_CONCURRENCY: usize = 4;

#[tauri::command]
pub async fn scan_all(app: AppHandle) -> Result<ScanSummary, String> {
    let scan_start = Instant::now();
    let categories = all_categories();
    let mut join_set = JoinSet::new();
    let sem = Arc::new(Semaphore::new(MAX_CONCURRENCY));

    for cat in categories {
        if !cat.is_available() {
            continue;
        }
        let app_clone = app.clone();
        let sem = sem.clone();

        join_set.spawn(async move {
            // Limit how many du processes run at once.
            let _permit = sem.acquire_owned().await.ok()?;
            let progress = tokio::task::spawn_blocking(move || cat.scan())
                .await
                .ok()?;
            let _ = app_clone.emit("scan_progress", &progress);
            Some(progress)
        });
    }

    let mut results: Vec<ScanProgress> = vec![];
    let deadline = Duration::from_secs(SCAN_DEADLINE_SECS);

    loop {
        let remaining = match deadline.checked_sub(scan_start.elapsed()) {
            Some(r) if !r.is_zero() => r,
            _ => {
                eprintln!("[scan] GLOBAL TIMEOUT — aborting remaining tasks");
                join_set.abort_all();
                break;
            }
        };

        match tokio::time::timeout(remaining, join_set.join_next()).await {
            // Timed out waiting → abort the rest
            Err(_) => {
                eprintln!("[scan] GLOBAL TIMEOUT — aborting remaining tasks");
                join_set.abort_all();
                break;
            }
            // All tasks finished
            Ok(None) => break,
            // One task finished
            Ok(Some(joined)) => {
                if let Ok(Some(progress)) = joined {
                    results.push(progress);
                }
            }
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

/// On-demand detailed breakdown for one category (when the user expands it).
#[tauri::command]
pub async fn scan_category_detail(category_id: String) -> Result<Vec<PathEntry>, String> {
    tokio::task::spawn_blocking(move || {
        all_categories()
            .into_iter()
            .find(|c| c.meta().id == category_id)
            .map(|c| c.detail())
            .unwrap_or_default()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_disk_info() -> Result<DiskInfo, String> {
    // system_profiler matches macOS "储存空间" panel exactly.
    if let Some(info) = disk_info_via_system_profiler() {
        return Ok(info);
    }
    disk_info_via_df()
}

/// Use system_profiler SPStorageDataType — same data source as macOS "储存空间" panel.
fn disk_info_via_system_profiler() -> Option<DiskInfo> {
    let output = std::process::Command::new("system_profiler")
        .args(["SPStorageDataType", "-json"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;

    // Note: system_profiler may exit non-zero on some macOS versions; don't check status.
    let json: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[disk_info] system_profiler JSON parse error: {e}");
            return None;
        }
    };

    let volumes = match json["SPStorageDataType"].as_array() {
        Some(v) => v,
        None => {
            eprintln!("[disk_info] system_profiler: SPStorageDataType key missing");
            return None;
        }
    };

    // Prefer volume mounted at "/" (Macintosh HD sealed snapshot).
    let vol = volumes
        .iter()
        .find(|v| v["mount_point"].as_str() == Some("/"))
        .or_else(|| volumes.iter().find(|v| v["_name"].as_str() == Some("Macintosh HD")))
        .or_else(|| {
            // Pick the volume with the largest size (the main disk).
            volumes.iter().max_by_key(|v| v["size_in_bytes"].as_u64().unwrap_or(0))
        })?;

    let total_bytes = match vol["size_in_bytes"].as_u64() {
        Some(v) if v > 0 => v,
        _ => {
            eprintln!("[disk_info] system_profiler: size_in_bytes missing or zero");
            return None;
        }
    };
    let available_bytes = vol["free_space_in_bytes"].as_u64().unwrap_or(0);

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

