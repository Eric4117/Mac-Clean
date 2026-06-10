use super::Category;
use crate::types::{CategoryMeta, ScanProgress};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn run_sh_timed(cmd: &str, timeout_secs: u64) -> u64 {
    let mut child = match std::process::Command::new("sh")
        .args(["-c", cmd])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return 0,
    };
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return 0;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => {
                let _ = child.kill();
                return 0;
            }
        }
    }
    let out = match child.wait_with_output() {
        Ok(o) => o,
        Err(_) => return 0,
    };
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u64>()
        .unwrap_or(0)
}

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
        let cmd = format!(
            r#"du -sk -- "{home}/Library/Application Support"/*/Cache \
                          "{home}/Library/Application Support"/*/Caches \
                          "{home}/Library/Containers"/*/Data/Library/Caches \
                          2>/dev/null | awk '{{s+=$1}} END {{print s}}'"#
        );
        let kb = run_sh_timed(&cmd, 10);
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
        let kb = run_sh_timed(&cmd, 8);
        ScanProgress {
            category_id: "electron_apps".into(),
            size_bytes: kb * 1024,
            file_count: 0,
            top_paths: vec![],
        }
    }
}
