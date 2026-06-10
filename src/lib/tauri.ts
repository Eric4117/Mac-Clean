import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ScanSummary, CleanResult, DiskInfo, ScanProgress } from "../types";

export async function scanAll(): Promise<ScanSummary> {
  return invoke<ScanSummary>("scan_all");
}

export async function cleanSelected(categories: string[]): Promise<CleanResult> {
  return invoke<CleanResult>("clean_selected", { request: { categories } });
}

export async function getDiskInfo(): Promise<DiskInfo> {
  return invoke<DiskInfo>("get_disk_info");
}

export function onScanProgress(
  cb: (progress: ScanProgress) => void
): Promise<UnlistenFn> {
  return listen<ScanProgress>("scan_progress", (e) => cb(e.payload));
}

export function onScanComplete(
  cb: (summary: ScanSummary) => void
): Promise<UnlistenFn> {
  return listen<ScanSummary>("scan_complete", (e) => cb(e.payload));
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
}
