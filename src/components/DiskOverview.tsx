import { formatBytes } from "../lib/tauri";
import type { DiskInfo } from "../types";

interface Props {
  diskInfo: DiskInfo | null;
  refreshing?: boolean;
  /** If provided, show a green "+X" badge next to the available text */
  freedBytes?: number;
}

export function DiskOverview({ diskInfo, refreshing = false, freedBytes }: Props) {
  if (!diskInfo) {
    return (
      <div className="w-[84px] h-[84px] rounded-full border-4 border-[var(--color-mac-border)] animate-pulse" />
    );
  }

  const usedPct = diskInfo.total_bytes > 0
    ? (diskInfo.total_bytes - diskInfo.available_bytes) / diskInfo.total_bytes
    : 0;
  const radius = 34;
  const circumference = 2 * Math.PI * radius;
  const strokeDashoffset = circumference * (1 - usedPct);
  const arcColor = usedPct > 0.85 ? "#ff3b30" : "#007aff";

  return (
    <div className="flex flex-col items-end gap-1">
      <div className="flex items-center gap-3">
        <div className="text-right">
          <div className="text-xs text-[var(--color-mac-secondary)]">
            {formatBytes(diskInfo.total_bytes - diskInfo.available_bytes)} / {formatBytes(diskInfo.total_bytes)}
          </div>
          <div className="text-xs text-[var(--color-mac-secondary)] flex items-center justify-end gap-1">
            可用 {formatBytes(diskInfo.available_bytes)}
            {freedBytes != null && freedBytes > 0 && (
              <span className="text-[#1a8c3a] font-semibold animate-fade-in">
                +{formatBytes(freedBytes)}
              </span>
            )}
          </div>
        </div>

        <div className="relative w-[84px] h-[84px]">
          <svg width="84" height="84" viewBox="0 0 84 84">
            <circle cx="42" cy="42" r={radius} fill="none" stroke="#e0e0e5" strokeWidth="7" />
            <circle
              cx="42" cy="42" r={radius}
              fill="none"
              stroke={arcColor}
              strokeWidth="7"
              strokeLinecap="round"
              strokeDasharray={circumference}
              strokeDashoffset={strokeDashoffset}
              transform="rotate(-90 42 42)"
              style={{ transition: "stroke-dashoffset 1.2s cubic-bezier(0.4,0,0.2,1)" }}
            />
          </svg>
          {refreshing ? (
            <div className="absolute inset-0 flex items-center justify-center">
              <div className="w-5 h-5 rounded-full border-2 border-[var(--color-mac-blue)] border-t-transparent animate-spin" />
            </div>
          ) : (
            <div className="absolute inset-0 flex flex-col items-center justify-center">
              <span className="text-[10px] text-[var(--color-mac-secondary)] leading-tight">已用</span>
              <span className="text-sm font-bold text-[var(--color-mac-text)] leading-tight">
                {Math.round(usedPct * 100)}%
              </span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
