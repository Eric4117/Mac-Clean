use super::{expand_home, shell_quote, Category};
use crate::types::{CategoryMeta, PathEntry, ScanProgress};
use std::path::PathBuf;

pub struct SystemCache;
impl Category for SystemCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "system_cache".into(),
            name: "系统缓存".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Caches")]
    }
}

pub struct SavedState;
impl Category for SavedState {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "saved_state".into(),
            name: "应用保存状态".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some("清理后 App 窗口位置和恢复状态将丢失".into()),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Saved Application State")]
    }
}

pub struct JunkFiles;
impl Category for JunkFiles {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "junk_files".into(),
            name: "垃圾文件 (.DS_Store)".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> { vec![] }

    fn scan(&self) -> ScanProgress {
        let junk = find_junk_files();
        let total_bytes: u64 = junk
            .iter()
            .filter_map(|p| p.metadata().ok())
            .map(|m| m.len())
            .sum();
        ScanProgress {
            category_id: "junk_files".into(),
            size_bytes: total_bytes,
            file_count: junk.len() as u64,
            top_paths: vec![],
        }
    }

    fn detail(&self) -> Vec<PathEntry> {
        let mut entries: Vec<PathEntry> = find_junk_files()
            .iter()
            .map(|p| PathEntry {
                path: p.display().to_string(),
                size_bytes: p.metadata().map(|m| m.len()).unwrap_or(0),
            })
            .collect();
        entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
        entries.truncate(50);
        entries
    }
}

pub fn find_junk_files() -> Vec<PathBuf> {
    let home = expand_home("~");
    let prune_dirs = [
        "node_modules", ".git", ".cargo", ".gradle", ".m2",
        "target", "Library", ".Trash", "Applications",
        "Movies", "Music", "Pictures", ".pub-cache",
        ".venv", "venv", "__pycache__", ".tox",
    ];
    let prune_expr: Vec<String> = prune_dirs
        .iter()
        .flat_map(|d| [format!("-name '{}'", d), "-prune".to_string(), "-o".to_string()])
        .collect();
    let names = r#"\( -name ".DS_Store" -o -name "__MACOSX" -o -name "Thumbs.db" \)"#;
    let cmd = format!(
        "find {} -maxdepth 6 {} {} -print 2>/dev/null | head -300",
        shell_quote(&home.display().to_string()),
        prune_expr.join(" "),
        names
    );

    // Reuse run_timed_sh to get raw output lines
    let mut child = match std::process::Command::new("sh")
        .args(["-c", &cmd])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return vec![];
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(_) => {
                let _ = child.kill();
                return vec![];
            }
        }
    }
    match child.wait_with_output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(PathBuf::from)
            .collect(),
        Err(_) => vec![],
    }
}
