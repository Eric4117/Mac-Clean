use crate::categories::{all_categories, scan_paths};
use crate::categories::system::find_junk_files;
use crate::types::{DiskInfo, PathEntry, ScanProgress, ScanSummary};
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
        let meta = cat.meta();
        let id = meta.id.clone();
        let paths = cat.target_paths();

        join_set.spawn(tokio::task::spawn_blocking(move || {
            let progress = if id == "junk_files" {
                let junk = find_junk_files();
                let total_bytes: u64 = junk
                    .iter()
                    .filter_map(|p| p.metadata().ok())
                    .map(|m| m.len())
                    .sum();
                ScanProgress {
                    category_id: id.clone(),
                    size_bytes: total_bytes,
                    file_count: junk.len() as u64,
                    top_paths: junk
                        .iter()
                        .take(50)
                        .map(|p| PathEntry {
                            path: p.display().to_string(),
                            size_bytes: p.metadata().map(|m| m.len()).unwrap_or(0),
                        })
                        .collect(),
                }
            } else {
                scan_paths(&id, &paths)
            };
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
