use super::{expand_home, shell_quote, Category};
use crate::types::{CategoryMeta, PathEntry, ScanProgress};
use std::path::PathBuf;

/// Find `.dmg` files directly under ~/Downloads (not subfolders).
pub fn find_dmg_files() -> Vec<PathBuf> {
    let downloads = expand_home("~/Downloads");
    if !downloads.exists() {
        return vec![];
    }
    let cmd = format!(
        "find {} -maxdepth 1 -type f -iname '*.dmg' -print 2>/dev/null",
        shell_quote(&downloads.display().to_string())
    );
    let out = std::process::Command::new("sh")
        .args(["-c", &cmd])
        .output()
        .unwrap_or_else(|_| std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: vec![],
            stderr: vec![],
        });
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(PathBuf::from)
        .collect()
}

pub struct DmgFiles;
impl Category for DmgFiles {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "dmg_files".into(),
            name: "DMG 安装包".into(),
            group: "其他".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> { vec![] }

    fn scan(&self) -> ScanProgress {
        let dmgs = find_dmg_files();
        let total_bytes: u64 = dmgs
            .iter()
            .filter_map(|p| p.metadata().ok())
            .map(|m| m.len())
            .sum();
        ScanProgress {
            category_id: "dmg_files".into(),
            size_bytes: total_bytes,
            file_count: dmgs.len() as u64,
            top_paths: vec![],
        }
    }

    fn detail(&self) -> Vec<PathEntry> {
        let mut entries: Vec<PathEntry> = find_dmg_files()
            .iter()
            .map(|p| PathEntry {
                path: p.display().to_string(),
                size_bytes: p.metadata().map(|m| m.len()).unwrap_or(0),
            })
            .collect();
        entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
        entries
    }
}

pub struct PlaywrightCache;
impl Category for PlaywrightCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "playwright".into(),
            name: "Playwright 浏览器".into(),
            group: "其他".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Caches/ms-playwright")]
            .into_iter()
            .filter(|p| p.exists())
            .collect()
    }
}

pub struct HuggingfaceCache;
impl Category for HuggingfaceCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "huggingface".into(),
            name: "HuggingFace 模型缓存".into(),
            group: "其他".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/.cache/huggingface")]
            .into_iter()
            .filter(|p| p.exists())
            .collect()
    }
}
