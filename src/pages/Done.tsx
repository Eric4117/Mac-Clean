import { useEffect, useState } from "react";
import { useCleanStore } from "../store/cleanStore";
import { formatBytes } from "../lib/tauri";

export function Done() {
  const { cleanResult, reset } = useCleanStore();
  const [displayed, setDisplayed] = useState(0);
  const target = cleanResult?.cleaned_size_bytes ?? 0;

  useEffect(() => {
    if (target === 0) return;
    const steps = 60;
    const step = target / steps;
    let current = 0;
    const timer = setInterval(() => {
      current += step;
      if (current >= target) {
        setDisplayed(target);
        clearInterval(timer);
      } else {
        setDisplayed(Math.floor(current));
      }
    }, 16);
    return () => clearInterval(timer);
  }, [target]);

  return (
    <div className="flex flex-col items-center justify-center h-screen gap-6 bg-[var(--color-mac-bg)] text-[var(--color-mac-text)]">
      <div className="text-6xl">✨</div>
      <div className="text-center">
        <p className="text-sm text-[var(--color-mac-secondary)] mb-1">已释放磁盘空间</p>
        <p className="text-4xl font-bold text-[var(--color-mac-blue)]">{formatBytes(displayed)}</p>
      </div>
      {cleanResult && (cleanResult.errors.length > 0 || cleanResult.skipped.length > 0) && (
        <div className="text-xs text-center max-w-xs">
          {cleanResult.skipped.length > 0 && (
            <p className="text-yellow-400">{cleanResult.skipped.join(", ")}</p>
          )}
          {cleanResult.errors.length > 0 && (
            <p className="text-[var(--color-mac-secondary)]">{cleanResult.errors.length} 个操作失败</p>
          )}
        </div>
      )}
      <button
        onClick={reset}
        className="px-8 py-2.5 rounded-xl bg-[var(--color-mac-card)] border border-[var(--color-mac-border)]
                   text-sm hover:bg-[var(--color-mac-border)] transition-colors"
      >
        完成
      </button>
    </div>
  );
}
