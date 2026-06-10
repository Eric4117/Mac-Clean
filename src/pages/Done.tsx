import { useEffect, useRef, useState } from "react";
import { useCleanStore } from "../store/cleanStore";
import { getDiskInfo, formatBytes } from "../lib/tauri";
import { DiskOverview } from "../components/DiskOverview";

export function Done() {
  const { cleanResult, diskInfo, setDiskInfo, reset } = useCleanStore();
  const [displayed, setDisplayed] = useState(0);
  const [refreshing, setRefreshing] = useState(false);
  const [freedDelta, setFreedDelta] = useState(0);
  const oldAvailableRef = useRef(diskInfo?.available_bytes ?? 0);
  const target = cleanResult?.cleaned_size_bytes ?? 0;

  // Animate freed-space counter
  useEffect(() => {
    if (target === 0) return;
    const steps = 60;
    const step = target / steps;
    let current = 0;
    const timer = setInterval(() => {
      current += step;
      if (current >= target) { setDisplayed(target); clearInterval(timer); }
      else setDisplayed(Math.floor(current));
    }, 16);
    return () => clearInterval(timer);
  }, [target]);

  // After 1s, refresh disk info and animate the ring
  useEffect(() => {
    const t = setTimeout(async () => {
      setRefreshing(true);
      try {
        const newInfo = await getDiskInfo();
        const delta = newInfo.available_bytes - oldAvailableRef.current;
        setDiskInfo(newInfo);
        if (delta > 0) setFreedDelta(delta);
      } catch (e) {
        console.error(e);
      } finally {
        setRefreshing(false);
      }
    }, 900);
    return () => clearTimeout(t);
  }, []);

  const fileCount = cleanResult?.cleaned_count ?? 0;

  return (
    <div className="flex flex-col items-center justify-center h-screen gap-5 bg-[var(--color-mac-bg)]">
      {/* Icon */}
      <div className="w-24 h-24 rounded-full bg-white border border-[var(--color-mac-border)] shadow-sm
                      flex items-center justify-center text-5xl">
        ✨
      </div>

      {/* Primary: freed space */}
      <div className="text-center">
        <p className="text-sm text-[var(--color-mac-secondary)] mb-1">已释放磁盘空间</p>
        <p className="text-4xl font-bold text-[var(--color-mac-blue)]">{formatBytes(displayed)}</p>
      </div>

      {/* Secondary: file count */}
      {fileCount > 0 && (
        <div className="text-sm text-[var(--color-mac-secondary)]">
          共清理 <span className="text-[var(--color-mac-text)] font-medium">{fileCount}</span> 个项目
        </div>
      )}

      {/* Disk overview — animates ring from old to new */}
      <div className="bg-white rounded-2xl border border-[var(--color-mac-border)] px-5 py-4 shadow-sm">
        <DiskOverview
          diskInfo={diskInfo}
          refreshing={refreshing}
          freedBytes={freedDelta}
        />
      </div>

      {/* Warnings / errors */}
      {cleanResult && (cleanResult.errors.length > 0 || cleanResult.skipped.length > 0) && (
        <div className="text-xs text-center max-w-xs px-4 space-y-1">
          {cleanResult.skipped.map((s, i) => (
            <p key={i} className="text-orange-500">{s}</p>
          ))}
          {cleanResult.errors.length > 0 && (
            <p className="text-[var(--color-mac-secondary)]">{cleanResult.errors.length} 个操作失败</p>
          )}
        </div>
      )}

      <button
        onClick={reset}
        className="mt-1 px-8 py-2 rounded-xl border border-[var(--color-mac-border)] bg-white
                   text-sm text-[var(--color-mac-text)] hover:bg-[var(--color-mac-bg)] transition-colors shadow-sm"
      >
        完成
      </button>
    </div>
  );
}
