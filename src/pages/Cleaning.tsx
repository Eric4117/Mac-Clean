import { useEffect, useRef, useState } from "react";
import { useCleanStore } from "../store/cleanStore";
import { cleanSelected, onCleanProgress, formatBytes, type CleanProgressEvent } from "../lib/tauri";

export function Cleaning() {
  const { selectedCategories, setCleanResult, setPage } = useCleanStore();
  const [logs, setLogs] = useState<CleanProgressEvent[]>([]);
  const [totalSize, setTotalSize] = useState(0);
  const [count, setCount] = useState(0);
  const scrollRef = useRef<HTMLDivElement>(null);
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;

    let unlisten: (() => void) | null = null;

    (async () => {
      unlisten = await onCleanProgress((ev) => {
        setLogs((prev) => {
          const next = [...prev, ev];
          // keep at most 200 entries for display
          return next.length > 200 ? next.slice(next.length - 200) : next;
        });
        setTotalSize(ev.cleaned_size_bytes);
        setCount(ev.cleaned_count);
        // auto-scroll
        requestAnimationFrame(() => {
          scrollRef.current?.scrollTo({ top: scrollRef.current.scrollHeight, behavior: "smooth" });
        });
      });

      try {
        const result = await cleanSelected(Array.from(selectedCategories));
        setCleanResult(result);
        setPage("done");
      } catch (e) {
        console.error(e);
        setPage("done");
      } finally {
        unlisten?.();
      }
    })();

    return () => { unlisten?.(); };
  }, []);

  const shortPath = (p: string) => {
    const home = p.startsWith("/Users/") ? p.replace(/^\/Users\/[^/]+/, "~") : p;
    // trim to last 3 segments for display
    const parts = home.split("/");
    return parts.length > 4 ? "…/" + parts.slice(-3).join("/") : home;
  };

  return (
    <div className="flex flex-col h-screen bg-[var(--color-mac-bg)] text-[var(--color-mac-text)]">
      {/* Header */}
      <div className="px-5 pt-5 pb-4">
        <div className="flex items-center gap-3 mb-1">
          <div className="w-3 h-3 rounded-full bg-[var(--color-mac-blue)] animate-pulse" />
          <h1 className="text-base font-bold">正在清理...</h1>
        </div>
        <p className="text-xs text-[var(--color-mac-secondary)] pl-6">
          已删除 <span className="text-[var(--color-mac-text)] font-medium">{count}</span> 项
          {totalSize > 0 && (
            <>，释放 <span className="text-[var(--color-mac-blue)] font-medium">{formatBytes(totalSize)}</span></>
          )}
        </p>
      </div>

      {/* Log scroll area */}
      <div
        ref={scrollRef}
        className="flex-1 overflow-y-auto px-5 pb-4 font-mono"
      >
        {logs.length === 0 && (
          <div className="text-xs text-[var(--color-mac-secondary)] pt-4">准备中...</div>
        )}
        {logs.map((log, i) => (
          <div
            key={i}
            className="flex items-baseline gap-2 py-0.5 border-b border-[var(--color-mac-border)] last:border-b-0"
          >
            <span className="text-[10px] text-[var(--color-mac-secondary)] shrink-0 w-16 text-right">
              {log.size_bytes > 0 ? formatBytes(log.size_bytes) : "—"}
            </span>
            <span className="text-[11px] text-[#1a7a40] shrink-0 truncate max-w-[80px]">{log.category_name}</span>
            <span className="text-[11px] text-[var(--color-mac-text)] truncate opacity-80">
              {shortPath(log.path)}
            </span>
          </div>
        ))}
      </div>

      {/* Bottom bar */}
      <div className="px-5 py-3 bg-white border-t border-[var(--color-mac-border)]">
        <div className="flex items-center justify-center gap-2 text-xs text-[var(--color-mac-secondary)]">
          <div className="w-3 h-3 rounded-full border-2 border-[var(--color-mac-blue)] border-t-transparent animate-spin" />
          清理进行中，请勿关闭窗口
        </div>
      </div>
    </div>
  );
}
