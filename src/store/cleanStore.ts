import { create } from "zustand";
import type { ScanProgress, CleanResult, DiskInfo, ScanState, AppPage } from "../types";
import { RISKY_IDS } from "../lib/categories";

interface CleanStore {
  page: AppPage;
  scanState: ScanState;
  scanResults: Record<string, ScanProgress>;
  selectedCategories: Set<string>;
  cleanResult: CleanResult | null;
  diskInfo: DiskInfo | null;

  setPage: (page: AppPage) => void;
  setScanState: (state: ScanState) => void;
  updateScanProgress: (progress: ScanProgress) => void;
  setScanResults: (results: ScanProgress[]) => void;
  toggleCategory: (id: string) => void;
  selectAll: () => void;
  deselectAll: () => void;
  setCleanResult: (result: CleanResult) => void;
  setDiskInfo: (info: DiskInfo) => void;
  reset: () => void;
}

export const useCleanStore = create<CleanStore>((set, _get) => ({
  page: "home",
  scanState: "idle",
  scanResults: {},
  selectedCategories: new Set(),
  cleanResult: null,
  diskInfo: null,

  setPage: (page) => set({ page }),
  setScanState: (scanState) => set({ scanState }),
  updateScanProgress: (progress) =>
    set((s) => ({
      scanResults: { ...s.scanResults, [progress.category_id]: progress },
    })),
  setScanResults: (results) =>
    set({
      scanResults: Object.fromEntries(results.map((r) => [r.category_id, r])),
      // risky 分类默认不勾选，其余有大小的默认勾选
      selectedCategories: new Set(
        results
          .filter((r) => r.size_bytes > 0 && !RISKY_IDS.has(r.category_id))
          .map((r) => r.category_id)
      ),
    }),
  toggleCategory: (id) =>
    set((s) => {
      const next = new Set(s.selectedCategories);
      next.has(id) ? next.delete(id) : next.add(id);
      return { selectedCategories: next };
    }),
  selectAll: () =>
    set((s) => ({
      selectedCategories: new Set(Object.keys(s.scanResults)),
    })),
  deselectAll: () => set({ selectedCategories: new Set() }),
  setCleanResult: (cleanResult) => set({ cleanResult }),
  setDiskInfo: (diskInfo) => set({ diskInfo }),
  reset: () =>
    set({
      page: "home",
      scanState: "idle",
      scanResults: {},
      selectedCategories: new Set(),
      cleanResult: null,
    }),
}));
