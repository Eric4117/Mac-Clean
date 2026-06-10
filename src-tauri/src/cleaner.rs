use crate::categories::{all_categories, dir_size};
use crate::categories::dev_other::find_dmg_files;
use crate::categories::system::find_junk_files;
use crate::types::{CleanRequest, CleanResult};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter};

const FORBIDDEN_PREFIXES: &[&str] = &[
    "/System", "/usr", "/bin", "/sbin", "/private/etc",
    "/Applications", "/Library/Frameworks",
];

fn is_safe_path(path: &Path) -> bool {
    let s = path.display().to_string();
    let home = std::env::var("HOME").unwrap_or_default();
    let safe_roots = [
        home.as_str(), "/var/log", "/private/var/log",
        "/private/var/tmp", "/tmp",
    ];
    let in_safe_root = safe_roots.iter().any(|root| s.starts_with(root));
    let not_forbidden = !FORBIDDEN_PREFIXES.iter().any(|f| s.starts_with(f));
    let not_bare_home = s != home && s != "/";
    in_safe_root && not_forbidden && not_bare_home
}

fn delete_path(path: &Path) -> Result<u64, String> {
    if !path.exists() {
        return Ok(0);
    }
    if !is_safe_path(path) {
        return Err(format!("unsafe path blocked: {}", path.display()));
    }
    let size = if path.is_dir() {
        dir_size(path).0
    } else {
        path.metadata().map(|m| m.len()).unwrap_or(0)
    };
    if path.is_dir() {
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let p = entry.path();
                if p.is_dir() {
                    let _ = std::fs::remove_dir_all(&p);
                } else {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    } else {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(size)
}

fn sudo_delete(paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let path_args: Vec<String> = paths
        .iter()
        .filter(|p| is_safe_path(p))
        .map(|p| format!("rm -rf {}/*", shell_escape(p.display().to_string())))
        .collect();
    if path_args.is_empty() {
        return Ok(());
    }
    let script = path_args.join("; ");
    let apple_script = format!(
        "do shell script \"{}\" with administrator privileges",
        script.replace('"', "\\\"")
    );
    let result = Command::new("osascript")
        .args(["-e", &apple_script])
        .output()
        .map_err(|e| e.to_string())?;

    if result.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&result.stderr).to_string();
        Err(stderr)
    }
}

fn shell_escape(s: String) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

#[derive(Clone, Serialize)]
struct CleanProgress {
    path: String,
    size_bytes: u64,
    category_name: String,
    cleaned_count: u64,
    cleaned_size_bytes: u64,
}

#[tauri::command]
pub async fn clean_selected(app: AppHandle, request: CleanRequest) -> CleanResult {
    let categories = all_categories();
    let cat_map: std::collections::HashMap<String, &dyn crate::categories::Category> = categories
        .iter()
        .map(|c| (c.meta().id.clone(), c.as_ref()))
        .collect();

    let mut cleaned_size = 0u64;
    let mut cleaned_count = 0u64;
    let mut skipped = vec![];
    let mut errors = vec![];
    let mut sudo_paths: Vec<PathBuf> = vec![];

    macro_rules! emit_progress {
        ($path:expr, $size:expr, $cat_name:expr) => {
            let _ = app.emit("clean-progress", CleanProgress {
                path: $path.to_string(),
                size_bytes: $size,
                category_name: $cat_name.to_string(),
                cleaned_count,
                cleaned_size_bytes: cleaned_size,
            });
            std::thread::sleep(std::time::Duration::from_millis(2));
        };
    }

    for cat_id in &request.categories {
        let Some(cat) = cat_map.get(cat_id.as_str()) else {
            continue;
        };
        let meta = cat.meta();
        let cat_name = meta.name.clone();

        if meta.id == "junk_files" {
            for p in find_junk_files() {
                match delete_path(&p) {
                    Ok(size) => {
                        cleaned_size += size;
                        cleaned_count += 1;
                        emit_progress!(p.display(), size, &cat_name);
                    }
                    Err(e) => errors.push(e),
                }
            }
            continue;
        }

        if meta.id == "dmg_files" {
            for p in find_dmg_files() {
                match delete_path(&p) {
                    Ok(size) => {
                        cleaned_size += size;
                        cleaned_count += 1;
                        emit_progress!(p.display(), size, &cat_name);
                    }
                    Err(e) => errors.push(e),
                }
            }
            continue;
        }

        if meta.requires_sudo {
            sudo_paths.extend(cat.target_paths());
            continue;
        }

        for path in cat.target_paths() {
            match delete_path(&path) {
                Ok(size) => {
                    cleaned_size += size;
                    cleaned_count += 1;
                    emit_progress!(path.display(), size, &cat_name);
                }
                Err(e) => errors.push(e),
            }
        }
    }

    if !sudo_paths.is_empty() {
        emit_progress!("正在请求管理员权限...", 0u64, "系统文件");
        match sudo_delete(&sudo_paths) {
            Ok(()) => {
                for p in &sudo_paths {
                    cleaned_count += 1;
                    emit_progress!(p.display(), 0u64, "系统文件 (sudo)");
                }
            }
            Err(e) => {
                if e.contains("User canceled") || e.contains("-128") {
                    skipped.push("sudo 授权已取消".to_string());
                } else {
                    errors.push(e);
                }
            }
        }
    }

    CleanResult {
        cleaned_size_bytes: cleaned_size,
        cleaned_count,
        skipped,
        errors,
    }
}
