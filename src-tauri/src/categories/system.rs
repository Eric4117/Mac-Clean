use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

pub struct SystemCache;
impl Category for SystemCache {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "system_cache".into(),
            name: "系统缓存".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Caches")]
    }
}

pub struct SavedState;
impl Category for SavedState {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "saved_state".into(),
            name: "应用保存状态".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Saved Application State")]
    }
}

pub struct JunkFiles;
impl Category for JunkFiles {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "junk_files".into(),
            name: "垃圾文件 (.DS_Store)".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~")]
    }
}

pub fn find_junk_files() -> Vec<PathBuf> {
    let home = expand_home("~");
    // Use system `find` with prune for known large dirs — much faster than walkdir
    let prune_dirs = [
        "node_modules", ".git", ".cargo", ".gradle", ".m2",
        "target", "Library", ".Trash", "Applications",
        "Movies", "Music", "Pictures", ".pub-cache",
    ];
    let prune_expr: Vec<String> = prune_dirs
        .iter()
        .flat_map(|d| [format!("-name '{}'", d), "-prune".to_string(), "-o".to_string()])
        .collect();
    let names = r#"\( -name ".DS_Store" -o -name "__MACOSX" -o -name "Thumbs.db" \)"#;
    let cmd = format!(
        "find {} {} {} -print 2>/dev/null | head -500",
        shell_quote(home.display().to_string()),
        prune_expr.join(" "),
        names
    );
    let out = std::process::Command::new("sh")
        .args(["-c", &cmd])
        .output()
        .unwrap_or_else(|_| std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: vec![],
            stderr: vec![],
        });
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(PathBuf::from)
        .collect()
}

fn shell_quote(s: String) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
