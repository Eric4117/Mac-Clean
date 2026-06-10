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
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        // Archives = 已打包的 IPA/App，不是缓存，不清理
        // iOS DeviceSupport = 真机调试符号，删后需重新连机下载，单独列为 risky 分类
        vec![
            "~/Library/Developer/Xcode/DerivedData",
            "~/Library/Developer/CoreSimulator/Caches",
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

pub struct XcodeDeviceSupport;
impl Category for XcodeDeviceSupport {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "xcode_device_support".into(),
            name: "Xcode 真机调试符号".into(),
            group: "Apple 开发工具".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some("删除后连接真机调试时需重新下载（每版本 2–6 GB）".into()),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec!["~/Library/Developer/Xcode/iOS DeviceSupport"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
    fn is_available(&self) -> bool {
        expand_home("~/Library/Developer/Xcode/iOS DeviceSupport").exists()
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
            risky: false,
            risk_note: None,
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
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        // ~/.cocoapods/repos = 规格索引库，非缓存，删除后需 pod repo update 重新克隆，不清理
        vec!["~/Library/Caches/CocoaPods"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
    fn is_available(&self) -> bool {
        binary_exists("pod")
    }
}
