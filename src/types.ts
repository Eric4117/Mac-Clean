export interface CategoryMeta {
  id: string;
  name: string;
  group: string;
  requires_sudo: boolean;
  risky: boolean;
  risk_note?: string | null;
}

export interface PathEntry {
  path: string;
  size_bytes: number;
}

export interface ScanProgress {
  category_id: string;
  size_bytes: number;
  file_count: number;
  top_paths: PathEntry[];
}

export interface ScanSummary {
  total_size_bytes: number;
  results: ScanProgress[];
}

export interface CleanResult {
  cleaned_size_bytes: number;
  cleaned_count: number;
  skipped: string[];
  errors: string[];
}

export interface DiskInfo {
  total_bytes: number;
  used_bytes: number;
  available_bytes: number;
}

export type ScanState = "idle" | "scanning" | "done";
export type AppPage = "home" | "result" | "cleaning" | "done";
