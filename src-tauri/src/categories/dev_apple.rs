use super::{binary_exists, expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

pub struct XcodeCache;
impl Category for XcodeCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "xcode".into(),
            name: "Xcode".into(),
            group: "Apple 开发工具".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![
            "~/Library/Developer/Xcode/DerivedData",
            "~/Library/Developer/Xcode/Archives",
            "~/Library/Developer/CoreSimulator/Caches",
            "~/Library/Developer/Xcode/iOS DeviceSupport",
            "~/Library/Logs/CoreSimulator",
        ]
        .iter()
        .map(|p| expand_home(p))
        .filter(|p| p.exists())
        .collect()
    }
    fn is_available(&self) -> bool {
        expand_home("~/Library/Developer/Xcode").exists()
    }
}

pub struct SwiftPmCache;
impl Category for SwiftPmCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "swift_pm".into(),
            name: "Swift Package Manager".into(),
            group: "Apple 开发工具".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec!["~/Library/Caches/org.swift.swiftpm", "~/.swiftpm"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
}

pub struct CocoaPodsCache;
impl Category for CocoaPodsCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "cocoapods".into(),
            name: "CocoaPods".into(),
            group: "Apple 开发工具".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec!["~/.cocoapods/repos", "~/Library/Caches/CocoaPods"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
    fn is_available(&self) -> bool {
        binary_exists("pod")
    }
}
