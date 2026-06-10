import { formatBytes } from "../lib/tauri";
import type { DiskInfo } from "../types";

interface Props {
  diskInfo: DiskInfo | null;
}

export function DiskOverview({ diskInfo }: Props) {
  if (!diskInfo) {
    return (
      <div className="flex items-center justify-center w-32 h-32">
        <div className="w-24 h-24 rounded-full border-4 border-[var(--color-mac-border)] animate-pulse" />
      </div>
    );
  }

  const usedPct = diskInfo.total_bytes > 0 ? diskInfo.used_bytes / diskInfo.total_bytes : 0;
  const radius = 52;
  const circumference = 2 * Math.PI * radius;
  const strokeDashoffset = circumference * (1 - usedPct);

  return (
    <div className="flex flex-col items-center gap-2">
      <div className="relative w-32 h-32">
        <svg width="128" height="128" viewBox="0 0 128 128">
          <circle cx="64" cy="64" r={radius} fill="none" stroke="var(--color-mac-border)" strokeWidth="8" />
          <circle
            cx="64" cy="64" r={radius} fill="none"
            stroke="var(--color-mac-blue)" strokeWidth="8"
            strokeLinecap="round"
            strokeDasharray={circumference}
            strokeDashoffset={strokeDashoffset}
            transform="rotate(-90 64 64)"
            style={{ transition: "stroke-dashoffset 0.8s ease" }}
          />
        </svg>
        <div className="absolute inset-0 flex flex-col items-center justify-center">
          <span className="text-xs text-[var(--color-mac-secondary)]">已用</span>
          <span className="text-sm font-semibold text-[var(--color-mac-text)]">
            {Math.round(usedPct * 100)}%
          </span>
        </div>
      </div>
      <div className="text-center">
        <div className="text-xs text-[var(--color-mac-secondary)]">
          {formatBytes(diskInfo.used_bytes)} / {formatBytes(diskInfo.total_bytes)}
        </div>
        <div className="text-xs text-[var(--color-mac-secondary)]">
          可用 {formatBytes(diskInfo.available_bytes)}
        </div>
      </div>
    </div>
  );
}
