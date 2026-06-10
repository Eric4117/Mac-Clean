use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

pub struct DmgFiles;
impl Category for DmgFiles {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "dmg_files".into(),
            name: "DMG 安装包".into(),
            group: "其他".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        let downloads = expand_home("~/Downloads");
        if downloads.exists() {
            vec![downloads]
        } else {
            vec![]
        }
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
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/.cache/huggingface")]
            .into_iter()
            .filter(|p| p.exists())
            .collect()
    }
}
