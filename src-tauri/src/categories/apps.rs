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
        // Return top-level dirs only; scanner will compute size per dir
        // Exclude electron apps (handled by ElectronApps category) and browsers
        const EXCLUDED: &[&str] = &[
            "Slack", "Discord", "Spotify", "Notion", "Postman",
            "zoom.us", "Microsoft Teams", "Figma", "Linear",
            "Google", "BraveSoftware", "Microsoft Edge",
            "Firefox", "Mozilla",
        ];

        let app_support = expand_home("~/Library/Application Support");
        let containers = expand_home("~/Library/Containers");
        let mut paths = vec![];

        if let Ok(entries) = std::fs::read_dir(&app_support) {
            for entry in entries.filter_map(|e| e.ok()) {
                let app_name = entry.file_name().to_string_lossy().to_string();
                if EXCLUDED.iter().any(|e| app_name.starts_with(e)) {
                    continue;
                }
                // Only add if Cache or Caches subdir exists
                for sub in &["Cache", "Caches"] {
                    let p = entry.path().join(sub);
                    if p.exists() {
                        paths.push(p);
                        break; // don't add both Cache and Caches for same app
                    }
                }
            }
        }
        // Containers: limit to first 50 to avoid runaway scans
        if let Ok(entries) = std::fs::read_dir(&containers) {
            let mut count = 0;
            for entry in entries.filter_map(|e| e.ok()) {
                if count >= 50 { break; }
                let p = entry.path().join("Data/Library/Caches");
                if p.exists() {
                    paths.push(p);
                    count += 1;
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
