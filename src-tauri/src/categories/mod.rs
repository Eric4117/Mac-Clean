pub mod apps;
pub mod browsers;
pub mod dev_apple;
pub mod dev_ide;
pub mod dev_other;
pub mod dev_pkgmgr;
pub mod logs;
pub mod system;

use crate::types::{PathEntry, ScanProgress};
use std::path::{Path, PathBuf};

pub trait Category: Send + Sync {
    fn meta(&self) -> crate::types::CategoryMeta;
    fn target_paths(&self) -> Vec<PathBuf>;
    fn is_available(&self) -> bool {
        true
    }
    /// Override to provide a custom fast scan (e.g. glob-based single du call).
    fn scan(&self) -> ScanProgress {
        scan_paths(&self.meta().id, &self.target_paths())
    }

    /// On-demand detailed breakdown (top entries by size), computed when the
    /// user expands a category.
    ///   - single target dir → list its children
    ///   - multiple targets   → list each target's own size
    fn detail(&self) -> Vec<PathEntry> {
        let paths = self.target_paths();
        let mut entries = if paths.len() == 1 {
            top_entries(&paths[0], 50)
        } else {
            du_entries(&paths)
        };
        entries.truncate(50);
        entries
    }
}

pub fn expand_home(path: &str) -> PathBuf {
    if path.starts_with('~') {
        let home = std::env::var("HOME").unwrap_or_default();
        PathBuf::from(path.replacen('~', &home, 1))
    } else {
        PathBuf::from(path)
    }
}

pub fn binary_exists(name: &str) -> bool {
    std::process::Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Total size (bytes) of the given paths via a SINGLE `du -sk` process.
///
/// Design notes (learned the hard way):
///   - One `du` process per category. NO `xargs -P` fan-out — running 30
///     categories × 4 workers = 120 concurrent du processes thrashes the SSD
///     and makes everything dramatically slower (looks like a hang).
///   - `du -sk -- p1 p2 ...` accepts many paths and prints one line each;
///     awk sums them. Paths are shell-quoted to survive spaces.
///   - Hard per-process timeout so a pathological dir can't stall forever.
pub fn du_sum(paths: &[PathBuf], timeout_secs: u64) -> u64 {
    let existing: Vec<String> = paths
        .iter()
        .filter(|p| p.exists())
        .map(|p| shell_quote(&p.display().to_string()))
        .collect();
    if existing.is_empty() {
        return 0;
    }
    let cmd = format!(
        "du -sk -- {} 2>/dev/null | awk '{{s+=$1}} END {{print s+0}}'",
        existing.join(" ")
    );
    run_timed_sh(&cmd, timeout_secs).map(|kb| kb * 1024).unwrap_or(0)
}

pub fn dir_size(path: &Path) -> (u64, u64) {
    (du_sum(std::slice::from_ref(&path.to_path_buf()), 12), 0)
}

/// Run a shell command with a hard wall-clock timeout.
/// Returns the last line parsed as u64 (KB from du awk output), or None on timeout/error.
pub fn run_timed_sh(cmd: &str, timeout_secs: u64) -> Option<u64> {
    let mut child = std::process::Command::new("sh")
        .args(["-c", cmd])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(_) => {
                let _ = child.kill();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    s.trim().lines().last()?.trim().parse().ok()
}

pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Top N direct children by size, using `du -sk 'path'/*` (space-safe).
pub fn top_entries(path: &Path, limit: usize) -> Vec<PathEntry> {
    if !path.exists() {
        return vec![];
    }
    // Quote the dir so spaces survive; `/*` glob expands to direct children.
    let cmd = format!(
        "du -sk -- {}/* 2>/dev/null",
        shell_quote(&path.display().to_string())
    );
    let out = std::process::Command::new("sh").args(["-c", &cmd]).output();
    let Ok(out) = out else { return vec![] };
    let stdout = String::from_utf8_lossy(&out.stdout);

    let mut entries: Vec<PathEntry> = stdout
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(2, '\t');
            let kb: u64 = parts.next()?.trim().parse().ok()?;
            let p = parts.next()?.trim().to_string();
            Some(PathEntry { path: p, size_bytes: kb * 1024 })
        })
        .collect();

    entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    entries.truncate(limit);
    entries
}

/// Per-path sizes via a single `du -sk -- p1 p2 ...` call (one line per path).
pub fn du_entries(paths: &[PathBuf]) -> Vec<PathEntry> {
    let existing: Vec<String> = paths
        .iter()
        .filter(|p| p.exists())
        .map(|p| shell_quote(&p.display().to_string()))
        .collect();
    if existing.is_empty() {
        return vec![];
    }
    let cmd = format!("du -sk -- {} 2>/dev/null", existing.join(" "));
    let out = std::process::Command::new("sh").args(["-c", &cmd]).output();
    let Ok(out) = out else { return vec![] };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut entries: Vec<PathEntry> = stdout
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(2, '\t');
            let kb: u64 = parts.next()?.trim().parse().ok()?;
            let p = parts.next()?.trim().to_string();
            Some(PathEntry { path: p, size_bytes: kb * 1024 })
        })
        .filter(|e| e.size_bytes > 0)
        .collect();
    entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    entries
}

/// Initial scan: total size only, via a single du process over all paths.
/// Top entries are fetched on demand when the user expands a category.
pub fn scan_paths(category_id: &str, paths: &[PathBuf]) -> ScanProgress {
    ScanProgress {
        category_id: category_id.to_string(),
        size_bytes: du_sum(paths, 12),
        file_count: 0,
        top_paths: vec![],
    }
}

pub fn all_categories() -> Vec<Box<dyn Category>> {
    vec![
        Box::new(system::SystemCache),
        Box::new(system::SavedState),
        Box::new(system::JunkFiles),
        Box::new(logs::UserLogs),
        Box::new(logs::SystemLogs),
        Box::new(logs::CrashReports),
        Box::new(logs::TmpFiles),
        Box::new(apps::AppCache),
        Box::new(apps::ElectronApps),
        Box::new(browsers::ChromeCache),
        Box::new(browsers::SafariCache),
        Box::new(browsers::FirefoxCache),
        Box::new(browsers::BraveCache),
        Box::new(browsers::ArcCache),
        Box::new(browsers::EdgeCache),
        Box::new(dev_apple::XcodeCache),
        Box::new(dev_apple::XcodeDeviceSupport),
        Box::new(dev_apple::SwiftPmCache),
        Box::new(dev_apple::CocoaPodsCache),
        Box::new(dev_pkgmgr::HomebrewCache),
        Box::new(dev_pkgmgr::NodeCache),
        Box::new(dev_pkgmgr::PythonCache),
        Box::new(dev_pkgmgr::RustCache),
        Box::new(dev_pkgmgr::JavaCache),
        Box::new(dev_pkgmgr::FlutterCache),
        Box::new(dev_pkgmgr::RubyCache),
        Box::new(dev_ide::VscodeCache),
        Box::new(dev_ide::JetbrainsCache),
        Box::new(dev_other::DmgFiles),
        Box::new(dev_other::PlaywrightCache),
        Box::new(dev_other::HuggingfaceCache),
    ]
}
