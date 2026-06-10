use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryMeta {
    pub id: String,
    pub name: String,
    pub group: String,
    pub requires_sudo: bool,
    /// If true: default unchecked in result page, show caution badge.
    /// Covers items that are safe to delete but have noticeable side effects
    /// (e.g. window state lost, packages need re-downloading).
    pub risky: bool,
    /// Short warning shown under the category name when risky = true.
    pub risk_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub category_id: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub top_paths: Vec<PathEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathEntry {
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub total_size_bytes: u64,
    pub results: Vec<ScanProgress>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanRequest {
    pub categories: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanResult {
    pub cleaned_size_bytes: u64,
    pub cleaned_count: u64,
    pub skipped: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
}
