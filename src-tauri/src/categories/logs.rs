use super::{expand_home, Category};
use crate::types::CategoryMeta;
use std::path::PathBuf;

pub struct UserLogs;
impl Category for UserLogs {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "user_logs".into(),
            name: "用户日志".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
            risky: true,
            risk_note: Some("清理后历史排错日志将不可查".into()),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Logs")]
    }
}

pub struct SystemLogs;
impl Category for SystemLogs {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "system_logs".into(),
            name: "系统日志".into(),
            group: "系统 & 日志".into(),
            requires_sudo: true,
            risky: true,
            risk_note: Some("系统排障历史将丢失，需管理员授权".into()),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![PathBuf::from("/var/log")]
    }
}

pub struct CrashReports;
impl Category for CrashReports {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "crash_reports".into(),
            name: "崩溃报告".into(),
            group: "系统 & 日志".into(),
            requires_sudo: false,
            risky: false,
            risk_note: None,
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![expand_home("~/Library/Logs/DiagnosticReports")]
    }
}

pub struct TmpFiles;
impl Category for TmpFiles {
    fn meta(&self) -> CategoryMeta {
        CategoryMeta {
            id: "tmp_files".into(),
            name: "临时文件".into(),
            group: "系统 & 日志".into(),
            requires_sudo: true,
            risky: true,
            risk_note: Some("运行中程序可能正在使用 /tmp 下文件，需管理员授权".into()),
        }
    }
    fn target_paths(&self) -> Vec<PathBuf> {
        vec![PathBuf::from("/private/var/tmp")]
    }
}
