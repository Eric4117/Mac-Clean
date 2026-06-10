use super::{binary_exists, expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

macro_rules! pkgmgr_category {
    ($name:ident, $id:expr, $label:expr, $group:expr, $paths:expr, $check:expr) => {
        pub struct $name;
        impl Category for $name {
            fn meta(&self) -> CategoryMeta {
                CategoryMeta {
                    id: $id.into(),
                    name: $label.into(),
                    group: $group.into(),
                    requires_sudo: false,
                    risky: false,
                    risk_note: None,
                }
            }
            fn target_paths(&self) -> Vec<PathBuf> {
                $paths
                    .iter()
                    .map(|p| expand_home(p))
                    .filter(|p| p.exists())
                    .collect()
            }
            fn is_available(&self) -> bool {
                $check
            }
        }
    };
}

pkgmgr_category!(
    HomebrewCache,
    "homebrew",
    "Homebrew",
    "包管理器",
    ["~/Library/Caches/Homebrew"],
    binary_exists("brew")
);

pkgmgr_category!(
    NodeCache,
    "node_cache",
    "Node (npm/yarn/pnpm/bun)",
    "包管理器",
    [
        "~/.npm/_cacache",
        "~/Library/Caches/Yarn",
        "~/.pnpm-store",
        "~/.bun/install/cache",
        "~/.node-gyp"
    ],
    binary_exists("node")
);

pkgmgr_category!(
    RustCache,
    "rust_cache",
    "Rust (Cargo)",
    "包管理器",
    ["~/.cargo/registry/cache", "~/.cargo/git/db"],
    binary_exists("cargo")
);

// ──────────────────────────────────────────────────────────────────────
// 以下分类含有副作用，单独手写以便标记 risky

pub struct PythonCache;
impl Category for PythonCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "python_cache".into(),
            name: "Python (pip/conda/poetry)".into(),
            group: "包管理器".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some(
                "~/.conda/pkgs 为 conda 已下载包体，删后重建环境需重新联网下载".into(),
            ),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![
            "~/Library/Caches/pip",
            "~/Library/Caches/pypoetry",
            "~/.conda/pkgs",
            "~/.cache/uv",
        ]
        .iter()
        .map(|p| expand_home(p))
        .filter(|p| p.exists())
        .collect()
    }
    fn is_available(&self) -> bool {
        binary_exists("python3") || binary_exists("python")
    }
}

pub struct JavaCache;
impl Category for JavaCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "java_cache".into(),
            name: "Java (Gradle/Maven)".into(),
            group: "包管理器".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some(
                "~/.m2/repository 为 Maven 本地仓库，删除后首次构建需重新下载全部依赖".into(),
            ),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        // ~/.m2/repository 是本地仓库，不是纯缓存，但删除后可恢复，标为 risky 保留
        vec!["~/.gradle/caches", "~/.gradle/daemon", "~/.m2/repository"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
    fn is_available(&self) -> bool {
        binary_exists("java") || binary_exists("gradle") || binary_exists("mvn")
    }
}

pub struct FlutterCache;
impl Category for FlutterCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "flutter_cache".into(),
            name: "Flutter / Dart".into(),
            group: "包管理器".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some(
                "~/.pub-cache 为 Dart 包总仓，删除后所有项目需重新 flutter pub get".into(),
            ),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec!["~/.pub-cache", "~/.dart"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
    fn is_available(&self) -> bool {
        binary_exists("flutter") || binary_exists("dart")
    }
}

pub struct RubyCache;
impl Category for RubyCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "ruby_cache".into(),
            name: "Ruby (Gems)".into(),
            group: "包管理器".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some(
                "~/.gem 为已安装的 gem，删除后需要重新 gem install / bundle install".into(),
            ),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec!["~/.gem"]
            .iter()
            .map(|p| expand_home(p))
            .filter(|p| p.exists())
            .collect()
    }
    fn is_available(&self) -> bool {
        binary_exists("gem")
    }
}
