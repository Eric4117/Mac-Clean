import { useState } from "react";
import { useCleanStore } from "../store/cleanStore";
import { cleanSelected, formatBytes } from "../lib/tauri";
import { CategoryCard } from "../components/CategoryCard";
import { CategoryGroup } from "../components/CategoryGroup";
import { CleanConfirmDialog } from "../components/CleanConfirmDialog";
import { all_categories_meta } from "../lib/categories";

export function Result() {
  const {
    scanResults, selectedCategories, toggleCategory,
    selectAll, deselectAll, setCleanResult, setPage,
  } = useCleanStore();

  const [showConfirm, setShowConfirm] = useState(false);
  const [cleaning, setCleaning] = useState(false);

  const selectedList = Array.from(selectedCategories);
  const totalBytes = selectedList.reduce(
    (sum, id) => sum + (scanResults[id]?.size_bytes ?? 0), 0
  );
  const totalScanned = Object.values(scanResults).reduce((s, r) => s + r.size_bytes, 0);

  const metas = all_categories_meta();
  const scannedMetas = metas.filter((cat) => cat.id in scanResults);
  const groups = scannedMetas.reduce<Record<string, typeof metas>>((acc, cat) => {
    if (!acc[cat.group]) acc[cat.group] = [];
    acc[cat.group].push(cat);
    return acc;
  }, {});

  async function handleClean() {
    setShowConfirm(false);
    setCleaning(true);
    try {
      const result = await cleanSelected(selectedList);
      setCleanResult(result);
      setPage("done");
    } catch (e) {
      console.error(e);
    } finally {
      setCleaning(false);
    }
  }

  return (
    <div className="flex flex-col h-screen bg-[var(--color-mac-bg)] text-[var(--color-mac-text)]">
      <div className="flex items-center justify-between px-6 pt-8 pb-4">
        <div>
          <h1 className="text-xl font-bold">扫描完成</h1>
          <p className="text-xs text-[var(--color-mac-secondary)] mt-0.5">
            共发现 {formatBytes(totalScanned)} 可释放
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button onClick={selectAll} className="text-xs text-[var(--color-mac-blue)] hover:underline">全选</button>
          <span className="text-[var(--color-mac-border)]">|</span>
          <button onClick={deselectAll} className="text-xs text-[var(--color-mac-secondary)] hover:underline">取消</button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto px-6 pb-4">
        {Object.entries(groups).map(([groupName, cats]) => (
          <CategoryGroup key={groupName} title={groupName}>
            {cats.map((cat) => (
              <CategoryCard
                key={cat.id}
                id={cat.id}
                name={cat.name}
                requiresSudo={cat.requires_sudo}
                state="done"
                result={scanResults[cat.id]}
                checked={selectedCategories.has(cat.id)}
                onCheckedChange={() => toggleCategory(cat.id)}
              />
            ))}
          </CategoryGroup>
        ))}
      </div>

      <div className="px-6 py-4 border-t border-[var(--color-mac-border)]">
        <div className="flex items-center justify-between mb-3">
          <span className="text-sm text-[var(--color-mac-secondary)]">已选 {selectedList.length} 项</span>
          <span className="text-base font-semibold text-[var(--color-mac-blue)]">{formatBytes(totalBytes)}</span>
        </div>
        <button
          onClick={() => setShowConfirm(true)}
          disabled={selectedList.length === 0 || cleaning}
          className="w-full py-3 rounded-xl bg-red-500 hover:bg-red-600 text-white font-semibold
                     text-sm transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
        >
          {cleaning ? "清理中…" : "清理所选"}
        </button>
      </div>

      <CleanConfirmDialog
        open={showConfirm}
        totalBytes={totalBytes}
        itemCount={selectedList.length}
        onConfirm={handleClean}
        onCancel={() => setShowConfirm(false)}
      />
    </div>
  );
}
