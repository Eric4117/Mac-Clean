use crate::categories::{all_categories, dir_size, expand_home};
use crate::categories::system::find_junk_files;
use crate::types::{CleanRequest, CleanResult};
use std::path::{Path, PathBuf};
use std::process::Command;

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

#[tauri::command]
pub fn clean_selected(request: CleanRequest) -> CleanResult {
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

    for cat_id in &request.categories {
        let Some(cat) = cat_map.get(cat_id.as_str()) else {
            continue;
        };
        let meta = cat.meta();

        if meta.id == "junk_files" {
            for p in find_junk_files() {
                match delete_path(&p) {
                    Ok(size) => { cleaned_size += size; cleaned_count += 1; }
                    Err(e) => errors.push(e),
                }
            }
            continue;
        }

        if meta.id == "dmg_files" {
            let downloads = expand_home("~/Downloads");
            if let Ok(entries) = std::fs::read_dir(&downloads) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let p = entry.path();
                    if p.extension().map(|e| e == "dmg").unwrap_or(false) {
                        match delete_path(&p) {
                            Ok(size) => { cleaned_size += size; cleaned_count += 1; }
                            Err(e) => errors.push(e),
                        }
                    }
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
                Ok(size) => { cleaned_size += size; cleaned_count += 1; }
                Err(e) => errors.push(e),
            }
        }
    }

    if !sudo_paths.is_empty() {
        match sudo_delete(&sudo_paths) {
            Ok(()) => {}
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
