use super::Category;
use crate::types::{CategoryMeta, ScanProgress};
use std::path::PathBuf;

pub struct AppCache;
impl Category for AppCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "app_cache".into(),
            name: "应用缓存".into(),
            group: "应用缓存".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> { vec![] }

    fn scan(&self) -> ScanProgress {
        let home = std::env::var("HOME").unwrap_or_default();
        // One shell invocation using glob expansion — much faster than N individual du calls.
        let cmd = format!(
            r#"du -sk -- "{home}/Library/Application Support"/*/Cache \
                          "{home}/Library/Application Support"/*/Caches \
                          "{home}/Library/Containers"/*/Data/Library/Caches \
                          2>/dev/null | awk '{{s+=$1}} END {{print s}}'"#
        );
        let out = std::process::Command::new("sh")
            .args(["-c", &cmd])
            .output()
            .unwrap_or_else(|_| std::process::Output {
                status: std::process::ExitStatus::default(),
                stdout: vec![],
                stderr: vec![],
            });
        let kb: u64 = String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or(0);
        ScanProgress {
            category_id: "app_cache".into(),
            size_bytes: kb * 1024,
            file_count: 0,
            top_paths: vec![],
        }
    }
}

const ELECTRON_APPS: &[&str] = &[
    "Slack",
    "Discord",
    "Spotify",
    "Notion",
    "Postman",
    "zoom.us",
    "Microsoft Teams",
    "Figma",
    "Linear",
];

pub struct ElectronApps;
impl Category for ElectronApps {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "electron_apps".into(),
            name: "Electron 应用缓存".into(),
            group: "应用缓存".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> { vec![] }

    fn scan(&self) -> ScanProgress {
        let home = std::env::var("HOME").unwrap_or_default();
        let base = format!("{home}/Library/Application Support");
        let dirs: Vec<String> = ELECTRON_APPS
            .iter()
            .flat_map(|app| {
                vec![
                    format!(r#""{base}/{app}/Cache""#),
                    format!(r#""{base}/{app}/CachedData""#),
                    format!(r#""{base}/{app}/Code Cache""#),
                    format!(r#""{base}/{app}/GPUCache""#),
                ]
            })
            .collect();
        let cmd = format!(
            "du -sk -- {} 2>/dev/null | awk '{{s+=$1}} END {{print s}}'",
            dirs.join(" ")
        );
        let out = std::process::Command::new("sh")
            .args(["-c", &cmd])
            .output()
            .unwrap_or_else(|_| std::process::Output {
                status: std::process::ExitStatus::default(),
                stdout: vec![],
                stderr: vec![],
            });
        let kb: u64 = String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or(0);
        ScanProgress {
            category_id: "electron_apps".into(),
            size_bytes: kb * 1024,
            file_count: 0,
            top_paths: vec![],
        }
    }
}
