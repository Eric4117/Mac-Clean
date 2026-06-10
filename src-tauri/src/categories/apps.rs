use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

const EXCLUDED: &[&str] = &[
    "Slack", "Discord", "Spotify", "Notion", "Postman",
    "zoom.us", "Microsoft Teams", "Figma", "Linear",
    "Google", "BraveSoftware", "Microsoft Edge", "Firefox", "Mozilla",
    "Code", "Cursor",
];

pub struct AppCache;
impl Category for AppCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "app_cache".into(),
            name: "应用缓存".into(),
            group: "应用缓存".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    // Enumerate per-app Cache(s) dirs in Rust; default scan() runs one du over all.
    fn target_paths(&self) -> Vec<PathBuf> {
        let mut paths = vec![];
        let app_support = expand_home("~/Library/Application Support");
        if let Ok(entries) = std::fs::read_dir(&app_support) {
            for e in entries.filter_map(|e| e.ok()) {
                let name = e.file_name().to_string_lossy().to_string();
                if EXCLUDED.iter().any(|x| name.starts_with(x)) {
                    continue;
                }
                for sub in ["Cache", "Caches", "Code Cache", "GPUCache"] {
                    let p = e.path().join(sub);
                    if p.exists() {
                        paths.push(p);
                    }
                }
            }
        }
        let containers = expand_home("~/Library/Containers");
        if let Ok(entries) = std::fs::read_dir(&containers) {
            for e in entries.filter_map(|e| e.ok()) {
                let p = e.path().join("Data/Library/Caches");
                if p.exists() {
                    paths.push(p);
                }
            }
        }
        paths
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
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        let base = expand_home("~/Library/Application Support");
        let mut paths = vec![];
        for app in ELECTRON_APPS {
            for sub in ["Cache", "CachedData", "Code Cache", "GPUCache"] {
                let p = base.join(app).join(sub);
                if p.exists() {
                    paths.push(p);
                }
            }
        }
        paths
    }
}
