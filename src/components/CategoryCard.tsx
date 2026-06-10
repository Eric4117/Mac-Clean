import { useState } from "react";
import * as Checkbox from "@radix-ui/react-checkbox";
import { Check, Lock, ChevronDown, ChevronRight, TriangleAlert } from "lucide-react";
import { formatBytes, scanCategoryDetail } from "../lib/tauri";
import { FileTree } from "./FileTree";
import type { ScanProgress, PathEntry } from "../types";

type CardState = "idle" | "scanning" | "done";

// Category descriptions
const DESCRIPTIONS: Record<string, string> = {
  system_cache: "系统应用产生的缓存",
  saved_state: "系统记录的应用窗口状态",
  junk_files: "隐藏的系统垃圾文件",
  user_logs: "应用运行产生的日志文件",
  system_logs: "系统运行时产生的日志或报告，用于系统监控或排错",
  crash_reports: "应用崩溃时产生的诊断文件",
  tmp_files: "系统临时文件",
  app_cache: "各应用产生的缓存数据",
  electron_apps: "基于 Electron 的应用缓存",
  browser_chrome: "Chrome 浏览器缓存",
  browser_safari: "Safari 浏览器缓存",
  browser_firefox: "Firefox 浏览器缓存",
  browser_brave: "Brave 浏览器缓存",
  browser_arc: "Arc 浏览器缓存",
  browser_edge: "Edge 浏览器缓存",
  xcode: "Xcode 编译产物和模拟器缓存",
  swift_pm: "Swift 包管理器缓存",
  cocoapods: "CocoaPods 依赖缓存",
  homebrew: "Homebrew 安装包缓存",
  node_cache: "npm/yarn/pnpm/bun 依赖缓存",
  python_cache: "pip/conda/poetry 依赖缓存",
  rust_cache: "Cargo 编译缓存",
  java_cache: "Gradle/Maven 构建缓存",
  flutter_cache: "Flutter/Dart 依赖缓存",
  ruby_cache: "Ruby Gems 缓存",
  vscode_cache: "VS Code / Cursor 编辑器缓存",
  jetbrains_cache: "JetBrains IDE 缓存",
  dmg_files: "下载目录中的 DMG 安装包",
  playwright: "Playwright 测试浏览器",
  huggingface: "HuggingFace 模型缓存",
};

interface Props {
  id: string;
  name: string;
  requiresSudo: boolean;
  risky?: boolean;
  riskNote?: string | null;
  state: CardState;
  result?: ScanProgress;
  checked?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  showCheckbox?: boolean;
}

export function CategoryCard({
  id, name, requiresSudo, risky = false, riskNote,
  state, result, checked, onCheckedChange, showCheckbox = false,
}: Props) {
  const [open, setOpen] = useState(false);
  const [detail, setDetail] = useState<PathEntry[] | null>(null);
  const [loadingDetail, setLoadingDetail] = useState(false);
  const hasData = state === "done" && result && result.size_bytes > 0;
  const isEmpty = state === "done" && result && result.size_bytes === 0;
  const isScanning = state === "scanning";
  const desc = DESCRIPTIONS[id] ?? "";

  async function toggleOpen() {
    if (!hasData) return;
    const next = !open;
    setOpen(next);
    if (next && detail === null && !loadingDetail) {
      setLoadingDetail(true);
      try {
        setDetail(await scanCategoryDetail(id));
      } catch (e) {
        console.error(e);
        setDetail([]);
      } finally {
        setLoadingDetail(false);
      }
    }
  }

  return (
    <div className="border-b border-[var(--color-mac-border)] last:border-b-0">
      {/* Main row */}
      <div
        className="flex items-center gap-3 px-4 py-3 hover:bg-[#f0f0f5] transition-colors cursor-default"
        onClick={toggleOpen}
      >
        {/* Checkbox (result page only) */}
        {showCheckbox && (
          <Checkbox.Root
            checked={checked}
            onCheckedChange={(v) => { onCheckedChange?.(v === true); }}
            disabled={isEmpty as boolean}
            onClick={(e) => e.stopPropagation()}
            className="w-4 h-4 rounded border-2 border-[var(--color-mac-blue)] shrink-0
                       data-[state=checked]:bg-[var(--color-mac-blue)]
                       flex items-center justify-center"
          >
            <Checkbox.Indicator>
              <Check size={10} className="text-white" />
            </Checkbox.Indicator>
          </Checkbox.Root>
        )}

        {/* Expand arrow */}
        <div className="w-4 shrink-0 flex items-center justify-center">
          {hasData ? (
            open
              ? <ChevronDown size={13} className="text-[var(--color-mac-secondary)]" />
              : <ChevronRight size={13} className="text-[var(--color-mac-secondary)]" />
          ) : (
            <div className="w-4" />
          )}
        </div>

        {/* Name + description */}
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-1.5">
            <span className="text-sm font-medium text-[var(--color-mac-text)]">{name}</span>
            {requiresSudo && <Lock size={10} className="text-[var(--color-mac-secondary)]" />}
            {risky && (
              <span className="inline-flex items-center gap-0.5 text-[10px] px-1.5 py-0.5 rounded-full
                               bg-[#fff3cd] text-[#856404] font-medium shrink-0">
                <TriangleAlert size={9} />
                有副作用
              </span>
            )}
          </div>
          {risky && riskNote && (
            <p className="text-xs text-[#856404] mt-0.5 truncate">{riskNote}</p>
          )}
          {!risky && desc && (
            <p className="text-xs text-[var(--color-mac-secondary)] mt-0.5 truncate">{desc}</p>
          )}
        </div>

        {/* Right side: size + badge */}
        <div className="flex items-center gap-3 shrink-0">
          {isScanning && (
            <div className="w-3.5 h-3.5 rounded-full border-2 border-[var(--color-mac-blue)] border-t-transparent animate-spin" />
          )}
          {state === "done" && result && result.size_bytes > 0 && (
            <span className="text-sm text-[var(--color-mac-text)]">
              共 {formatBytes(result.size_bytes)}
            </span>
          )}
          {state === "done" && result && (
            result.size_bytes > 0
              ? <Badge type="warn">建议清理</Badge>
              : <Badge type="clean">很干净</Badge>
          )}
        </div>
      </div>

      {/* Expanded file tree (loaded on demand) */}
      {open && (
        <div className="bg-[#fafafa] border-t border-[var(--color-mac-border)]">
          {loadingDetail && (
            <div className="flex items-center gap-2 px-8 py-3 text-xs text-[var(--color-mac-secondary)]">
              <div className="w-3 h-3 rounded-full border-2 border-[var(--color-mac-blue)] border-t-transparent animate-spin" />
              正在加载详情…
            </div>
          )}
          {!loadingDetail && detail && detail.length > 0 && (
            <FileTree entries={detail} maxVisible={8} />
          )}
          {!loadingDetail && detail && detail.length === 0 && (
            <div className="px-8 py-3 text-xs text-[var(--color-mac-secondary)]">
              无法列出详细项目
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function Badge({ type, children }: { type: "clean" | "warn"; children: React.ReactNode }) {
  if (type === "clean") {
    return (
      <span className="text-xs px-2 py-0.5 rounded-full bg-[#e8f9ed] text-[#1a8c3a] font-medium">
        {children}
      </span>
    );
  }
  return (
    <span className="text-xs px-2 py-0.5 rounded-full bg-[#e5f0ff] text-[var(--color-mac-blue)] font-medium">
      {children}
    </span>
  );
}
