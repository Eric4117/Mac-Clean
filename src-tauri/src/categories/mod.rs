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

/// Compute directory size using parallel du on immediate children.
///
/// Algorithm:
///   1. List immediate children of the directory (capped at 150 entries)
///   2. Run `du -sk` on each child in parallel (4 workers via xargs -P4)
///   3. Sum results
///
/// Why this beats `du -sk <root>`:
///   - Parallelism: SSD handles concurrent reads well → ~4x faster
///   - Granular timeout: one slow subtree doesn't block the rest
///   - If the directory itself is small but deep, we skip the deep parts
pub fn dir_size(path: &Path) -> (u64, u64) {
    if !path.exists() {
        return (0, 0);
    }
    let p = path.display().to_string();
    // List direct children (files + dirs), pass to 4 parallel du workers.
    // `head -150` caps work; `2>/dev/null` silences permission errors.
    let cmd = format!(
        r#"ls -1A {q} 2>/dev/null | head -150 | \
           xargs -I{{}} -P4 du -sk -- {q}/{{}} 2>/dev/null | \
           awk '{{s+=$1}} END {{print s+0}}'"#,
        q = shell_quote(&p)
    );
    run_timed_sh(&cmd, 8)
        .map(|kb| (kb * 1024, 0))
        .unwrap_or((0, 0))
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

/// Top N direct children by size, using `du -sk path/*` (one syscall, very fast).
pub fn top_entries(path: &Path, limit: usize) -> Vec<PathEntry> {
    if !path.exists() {
        return vec![];
    }
    // du -sk on each direct child — macOS getattrlistbulk makes this fast
    let pattern = format!("{}/*", path.display());
    let out = std::process::Command::new("sh")
        .args(["-c", &format!("du -sk -- {}  2>/dev/null", &pattern)])
        .output();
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

/// Initial scan: only compute total size (no top_entries to avoid hundreds of du calls).
/// Top entries are fetched on demand when the user expands a category.
pub fn scan_paths(category_id: &str, paths: &[PathBuf]) -> ScanProgress {
    let mut total_bytes = 0u64;

    for path in paths {
        if !path.exists() {
            continue;
        }
        let (bytes, _) = dir_size(path);
        total_bytes += bytes;
    }

    ScanProgress {
        category_id: category_id.to_string(),
        size_bytes: total_bytes,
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
