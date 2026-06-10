import { useEffect, useRef } from "react";
import { useCleanStore } from "../store/cleanStore";
import { scanAll, getDiskInfo, onScanProgress, onScanComplete } from "../lib/tauri";
import { DiskOverview } from "../components/DiskOverview";
import { CategoryCard } from "../components/CategoryCard";
import { CategoryGroup } from "../components/CategoryGroup";
import { all_categories_meta } from "../lib/categories";
import type { UnlistenFn } from "@tauri-apps/api/event";

export function Home() {
  const {
    scanState, scanResults, diskInfo,
    setScanState, updateScanProgress, setScanResults,
    setDiskInfo, setPage,
  } = useCleanStore();

  const unlistenRef = useRef<UnlistenFn[]>([]);

  useEffect(() => {
    getDiskInfo().then(setDiskInfo).catch(console.error);
  }, []);

  async function handleScan() {
    if (scanState === "scanning") return;
    setScanState("scanning");

    const [unlistenProgress, unlistenComplete] = await Promise.all([
      onScanProgress(updateScanProgress),
      onScanComplete((summary) => {
        setScanResults(summary.results);
        setScanState("done");
        setPage("result");
      }),
    ]);
    unlistenRef.current = [unlistenProgress, unlistenComplete];

    try {
      await scanAll();
    } catch (e) {
      console.error(e);
      setScanState("idle");
    }
  }

  useEffect(() => () => { unlistenRef.current.forEach((fn) => fn()); }, []);

  const metas = all_categories_meta();
  const groups = metas.reduce<Record<string, typeof metas>>((acc, cat) => {
    if (!acc[cat.group]) acc[cat.group] = [];
    acc[cat.group].push(cat);
    return acc;
  }, {});

  return (
    <div className="flex flex-col h-screen bg-[var(--color-mac-bg)] text-[var(--color-mac-text)]">
      {/* Header */}
      <div className="flex items-center justify-between px-5 pt-6 pb-4 bg-[var(--color-mac-bg)]">
        <div>
          <h1 className="text-lg font-bold text-[var(--color-mac-text)]">mac_clean</h1>
          <p className="text-xs text-[var(--color-mac-secondary)] mt-0.5">macOS 系统清理工具</p>
        </div>
        <DiskOverview diskInfo={diskInfo} />
      </div>

      {/* Category list */}
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        {Object.entries(groups).map(([groupName, cats]) => {
          const groupTotal = cats.reduce((s, c) => s + (scanResults[c.id]?.size_bytes ?? 0), 0);
          return (
            <CategoryGroup key={groupName} title={groupName} totalBytes={groupTotal}>
              {cats.map((cat) => {
                const result = scanResults[cat.id];
                const cardState = scanState === "idle" ? "idle" : result ? "done" : "scanning";
                return (
                  <CategoryCard
                    key={cat.id}
                    id={cat.id}
                    name={cat.name}
                    requiresSudo={cat.requires_sudo}
                    state={cardState}
                    result={result}
                  />
                );
              })}
            </CategoryGroup>
          );
        })}
      </div>

      {/* Bottom bar */}
      <div className="px-4 py-3 bg-[var(--color-mac-bg)] border-t border-[var(--color-mac-border)]">
        <button
          onClick={handleScan}
          disabled={scanState === "scanning"}
          className="w-full py-2.5 rounded-xl bg-[var(--color-mac-blue)] text-white font-semibold
                     text-sm hover:opacity-90 active:opacity-80 transition-opacity
                     disabled:opacity-50 disabled:cursor-not-allowed"
        >
          {scanState === "scanning" ? "扫描中…" : "开始扫描"}
        </button>
      </div>
    </div>
  );
}
