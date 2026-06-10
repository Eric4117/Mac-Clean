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
    PythonCache,
    "python_cache",
    "Python (pip/conda/poetry)",
    "包管理器",
    [
        "~/Library/Caches/pip",
        "~/Library/Caches/pypoetry",
        "~/.conda/pkgs",
        "~/.cache/uv"
    ],
    binary_exists("python3") || binary_exists("python")
);

pkgmgr_category!(
    RustCache,
    "rust_cache",
    "Rust (Cargo)",
    "包管理器",
    ["~/.cargo/registry/cache", "~/.cargo/git/db"],
    binary_exists("cargo")
);

pkgmgr_category!(
    JavaCache,
    "java_cache",
    "Java (Gradle/Maven)",
    "包管理器",
    ["~/.gradle/caches", "~/.gradle/daemon", "~/.m2/repository"],
    binary_exists("java") || binary_exists("gradle") || binary_exists("mvn")
);

pkgmgr_category!(
    FlutterCache,
    "flutter_cache",
    "Flutter / Dart",
    "包管理器",
    ["~/.pub-cache", "~/.dart"],
    binary_exists("flutter") || binary_exists("dart")
);

pkgmgr_category!(
    RubyCache,
    "ruby_cache",
    "Ruby (Gems)",
    "包管理器",
    ["~/.gem"],
    binary_exists("gem")
);
