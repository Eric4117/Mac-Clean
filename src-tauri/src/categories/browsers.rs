use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

macro_rules! browser_category {
    ($name:ident, $id:expr, $label:expr, $paths:expr) => {
        pub struct $name;
        impl Category for $name {
            fn meta(&self) -> CategoryMeta {
                CategoryMeta {
                    id: $id.into(),
                    name: $label.into(),
                    group: "浏览器".into(),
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
        }
    };
}

browser_category!(
    ChromeCache,
    "browser_chrome",
    "Chrome",
    [
        "~/Library/Caches/Google/Chrome",
        "~/Library/Application Support/Google/Chrome/Default/Cache",
        "~/Library/Application Support/Google/Chrome/Default/Code Cache"
    ]
);

browser_category!(
    SafariCache,
    "browser_safari",
    "Safari",
    [
        "~/Library/Caches/com.apple.Safari",
        "~/Library/Caches/com.apple.WebKit.Networking"
    ]
);

browser_category!(
    FirefoxCache,
    "browser_firefox",
    "Firefox",
    ["~/Library/Caches/Firefox", "~/Library/Caches/Mozilla"]
);

browser_category!(
    BraveCache,
    "browser_brave",
    "Brave",
    [
        "~/Library/Caches/BraveSoftware/Brave-Browser",
        "~/Library/Application Support/BraveSoftware/Brave-Browser/Default/Cache"
    ]
);

browser_category!(
    ArcCache,
    "browser_arc",
    "Arc",
    ["~/Library/Caches/Company/Arc"]
);

browser_category!(
    EdgeCache,
    "browser_edge",
    "Edge",
    [
        "~/Library/Caches/Microsoft Edge",
        "~/Library/Application Support/Microsoft Edge/Default/Cache"
    ]
);
