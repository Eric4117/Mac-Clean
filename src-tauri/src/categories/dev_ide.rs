use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

pub struct VscodeCache;
impl Category for VscodeCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "vscode_cache".into(),
            name: "VS Code / Cursor".into(),
            group: "IDE".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![
            "~/Library/Application Support/Code/Cache",
            "~/Library/Application Support/Code/CachedData",
            "~/Library/Application Support/Code/CachedExtensions",
            "~/Library/Application Support/Code/User/workspaceStorage",
            "~/Library/Application Support/Cursor/Cache",
            "~/Library/Application Support/Cursor/CachedData",
        ]
        .iter()
        .map(|p| expand_home(p))
        .filter(|p| p.exists())
        .collect()
    }
}

pub struct JetbrainsCache;
impl Category for JetbrainsCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "jetbrains_cache".into(),
            name: "JetBrains IDEs".into(),
            group: "IDE".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec!["~/Library/Caches/JetBrains", "~/.cache/JetBrains"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
}
