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

pub fn dir_size(path: &Path) -> (u64, u64) {
    let mut total_bytes = 0u64;
    let mut file_count = 0u64;
    if !path.exists() {
        return (0, 0);
    }
    // Cap at 200k files per directory to prevent runaway scans
    const MAX_FILES: u64 = 200_000;
    for entry in walkdir::WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if file_count >= MAX_FILES {
            break;
        }
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                total_bytes += meta.len();
                file_count += 1;
            }
        }
    }
    (total_bytes, file_count)
}

pub fn top_entries(path: &Path, limit: usize) -> Vec<PathEntry> {
    if !path.exists() {
        return vec![];
    }
    let mut entries: Vec<PathEntry> = std::fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| {
            let p = e.path();
            let size = if p.is_dir() {
                dir_size(&p).0
            } else {
                p.metadata().map(|m| m.len()).unwrap_or(0)
            };
            PathEntry {
                path: p.display().to_string(),
                size_bytes: size,
            }
        })
        .collect();
    entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    entries.truncate(limit);
    entries
}

pub fn scan_paths(category_id: &str, paths: &[PathBuf]) -> ScanProgress {
    let mut total_bytes = 0u64;
    let mut total_count = 0u64;
    let mut all_top: Vec<PathEntry> = vec![];

    for path in paths {
        if !path.exists() {
            continue;
        }
        let (bytes, count) = dir_size(path);
        total_bytes += bytes;
        total_count += count;
        all_top.extend(top_entries(path, 20));
    }

    all_top.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    all_top.truncate(50);

    ScanProgress {
        category_id: category_id.to_string(),
        size_bytes: total_bytes,
        file_count: total_count,
        top_paths: all_top,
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
