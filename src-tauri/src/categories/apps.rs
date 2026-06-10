use super::{run_timed_sh, shell_quote, Category};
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
        // Single glob-based du: list Cache/Caches dirs for all apps, run in parallel.
        let cmd = format!(
            r#"ls -1d {h}/Library/Application\ Support/*/Cache \
                         {h}/Library/Application\ Support/*/Caches \
                         {h}/Library/Containers/*/Data/Library/Caches \
                         2>/dev/null | head -200 | \
               xargs -P4 du -sk 2>/dev/null | awk '{{s+=$1}} END {{print s+0}}'"#,
            h = shell_quote(&home)
        );
        let kb = run_timed_sh(&cmd, 10).unwrap_or(0);
        ScanProgress {
            category_id: "app_cache".into(),
            size_bytes: kb * 1024,
            file_count: 0,
            top_paths: vec![],
        }
    }
}

const ELECTRON_APPS: &[&str] = &[
    "Slack", "Discord", "Spotify", "Notion", "Postman",
    "zoom.us", "Microsoft Teams", "Figma", "Linear",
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
                    format!("{base}/{app}/Cache"),
                    format!("{base}/{app}/CachedData"),
                    format!("{base}/{app}/Code Cache"),
                    format!("{base}/{app}/GPUCache"),
                ]
            })
            .filter(|p| std::path::Path::new(p).exists())
            .map(|p| shell_quote(&p))
            .collect();

        if dirs.is_empty() {
            return ScanProgress {
                category_id: "electron_apps".into(),
                size_bytes: 0,
                file_count: 0,
                top_paths: vec![],
            };
        }

        let cmd = format!(
            "du -sk -- {} 2>/dev/null | awk '{{s+=$1}} END {{print s+0}}'",
            dirs.join(" ")
        );
        let kb = run_timed_sh(&cmd, 8).unwrap_or(0);
        ScanProgress {
            category_id: "electron_apps".into(),
            size_bytes: kb * 1024,
            file_count: 0,
            top_paths: vec![],
        }
    }
}
