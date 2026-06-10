use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;
use walkdir::WalkDir;

pub struct SystemCache;
impl Category for SystemCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "system_cache".into(),
            name: "系统缓存".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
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
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~")]
    }
}

// Directories to skip entirely during junk file scan (large or irrelevant)
const SKIP_DIRS: &[&str] = &[
    "node_modules", ".git", ".cargo", ".gradle", ".m2", ".pub-cache",
    "target",          // Rust build output
    "Library",         // covered by other categories
    ".Trash",
    "Applications",
    "Movies", "Music", "Pictures",
];

pub fn find_junk_files() -> Vec<PathBuf> {
    let home = expand_home("~");
    WalkDir::new(&home)
        .follow_links(false)
        .max_depth(5)
        .into_iter()
        .filter_entry(|e| {
            // Skip known large/irrelevant directories
            if e.file_type().is_dir() {
                let name = e.file_name().to_string_lossy();
                if SKIP_DIRS.iter().any(|s| *s == name.as_ref()) {
                    return false;
                }
            }
            true
        })
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy();
            name == ".DS_Store" || name == "__MACOSX" || name == "Thumbs.db"
        })
        .map(|e| e.into_path())
        .collect()
}
