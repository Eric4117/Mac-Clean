use super::{expand_home, Category};
use crate::types::CategoryMeta;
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
    fn target_paths(&self) -> Vec<PathBuf> {
        let app_support = expand_home("~/Library/Application Support");
        let containers = expand_home("~/Library/Containers");
        let mut paths = vec![];

        if let Ok(entries) = std::fs::read_dir(&app_support) {
            for entry in entries.filter_map(|e| e.ok()) {
                let cache = entry.path().join("Cache");
                if cache.exists() {
                    paths.push(cache);
                }
                let caches = entry.path().join("Caches");
                if caches.exists() {
                    paths.push(caches);
                }
            }
        }
        if let Ok(entries) = std::fs::read_dir(&containers) {
            for entry in entries.filter_map(|e| e.ok()) {
                let p = entry.path().join("Data/Library/Caches");
                if p.exists() {
                    paths.push(p);
                }
            }
        }
        paths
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
    fn target_paths(&self) -> Vec<PathBuf> {
        let base = expand_home("~/Library/Application Support");
        ELECTRON_APPS
            .iter()
            .flat_map(|app| {
                vec![
                    base.join(app).join("Cache"),
                    base.join(app).join("CachedData"),
                    base.join(app).join("Code Cache"),
                ]
            })
            .filter(|p| p.exists())
            .collect()
    }
}
