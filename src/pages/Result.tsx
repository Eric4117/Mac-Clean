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
  const totalBytes = selectedList.reduce((s, id) => s + (scanResults[id]?.size_bytes ?? 0), 0);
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
      {/* Header */}
      <div className="flex items-center justify-between px-5 pt-5 pb-4 bg-[var(--color-mac-bg)]">
        <div>
          <div className="flex items-baseline gap-2">
            <h1 className="text-base font-bold text-[var(--color-mac-text)]">系统垃圾</h1>
            <span className="text-xs text-[var(--color-mac-secondary)]">
              共 {formatBytes(totalScanned)}
              {totalBytes > 0 && (
                <span className="text-[var(--color-mac-blue)] ml-1">
                  ，已选择 {formatBytes(totalBytes)}
                </span>
              )}
            </span>
          </div>
        </div>
        <div className="flex items-center gap-3">
          <button onClick={selectAll} className="text-xs text-[var(--color-mac-blue)] hover:underline">全选</button>
          <button onClick={deselectAll} className="text-xs text-[var(--color-mac-secondary)] hover:underline">取消全选</button>
        </div>
      </div>

      {/* List */}
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        {Object.entries(groups).map(([groupName, cats]) => {
          const groupTotal = cats.reduce((s, c) => s + (scanResults[c.id]?.size_bytes ?? 0), 0);
          const groupSelected = cats
            .filter((c) => selectedCategories.has(c.id))
            .reduce((s, c) => s + (scanResults[c.id]?.size_bytes ?? 0), 0);
          return (
            <CategoryGroup
              key={groupName}
              title={groupName}
              totalBytes={groupTotal}
              selectedBytes={groupSelected}
            >
              {cats.map((cat) => (
                <CategoryCard
                  key={cat.id}
                  id={cat.id}
                  name={cat.name}
                  requiresSudo={cat.requires_sudo}
                  state="done"
                  result={scanResults[cat.id]}
                  showCheckbox
                  checked={selectedCategories.has(cat.id)}
                  onCheckedChange={() => toggleCategory(cat.id)}
                />
              ))}
            </CategoryGroup>
          );
        })}
      </div>

      {/* Bottom bar */}
      <div className="px-4 py-3 bg-white border-t border-[var(--color-mac-border)]">
        <button
          onClick={() => setShowConfirm(true)}
          disabled={selectedList.length === 0 || cleaning}
          className="w-full py-2.5 rounded-xl bg-[#ff3b30] hover:bg-[#d93026] text-white font-semibold
                     text-sm transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
        >
          {cleaning ? "清理中…" : `清理所选 ${selectedList.length > 0 ? formatBytes(totalBytes) : ""}`}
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
