import { useState } from "react";
import * as Checkbox from "@radix-ui/react-checkbox";
import { Check, Lock, ChevronDown } from "lucide-react";
import { formatBytes } from "../lib/tauri";
import { FileTree } from "./FileTree";
import type { ScanProgress } from "../types";

type CardState = "idle" | "scanning" | "done";

interface Props {
  id: string;
  name: string;
  requiresSudo: boolean;
  state: CardState;
  result?: ScanProgress;
  checked?: boolean;
  onCheckedChange?: (checked: boolean) => void;
}

export function CategoryCard({ name, requiresSudo, state, result, checked, onCheckedChange }: Props) {
  const [open, setOpen] = useState(false);
  const hasData = state === "done" && result && result.size_bytes > 0;
  const isEmpty = state === "done" && result && result.size_bytes === 0;

  return (
    <div className={`rounded-xl border p-3 transition-all ${isEmpty ? "border-[var(--color-mac-border)] opacity-40" : "border-[var(--color-mac-border)] bg-[var(--color-mac-card)]"}`}>
      <div className="flex items-start gap-2">
        {state === "done" && onCheckedChange && (
          <Checkbox.Root
            checked={checked}
            onCheckedChange={(v) => onCheckedChange(v === true)}
            disabled={isEmpty as boolean}
            className="mt-0.5 w-4 h-4 rounded border border-[var(--color-mac-border)] shrink-0
                       data-[state=checked]:bg-[var(--color-mac-blue)] data-[state=checked]:border-[var(--color-mac-blue)]
                       flex items-center justify-center"
          >
            <Checkbox.Indicator>
              <Check size={10} className="text-white" />
            </Checkbox.Indicator>
          </Checkbox.Root>
        )}
        <div className="flex-1 min-w-0">
          <div className="flex items-center justify-between gap-1">
            <div className="flex items-center gap-1 min-w-0">
              <span className="text-sm font-medium text-[var(--color-mac-text)] truncate">{name}</span>
              {requiresSudo && <Lock size={10} className="text-[var(--color-mac-secondary)] shrink-0" />}
            </div>
            {state === "scanning" && (
              <div className="w-3 h-3 rounded-full border-2 border-[var(--color-mac-blue)] border-t-transparent animate-spin shrink-0" />
            )}
            {state === "done" && result && result.size_bytes > 0 && (
              <span className="text-xs font-semibold text-[var(--color-mac-blue)] shrink-0">{formatBytes(result.size_bytes)}</span>
            )}
            {isEmpty && <span className="text-xs text-[var(--color-mac-secondary)] shrink-0">无缓存</span>}
          </div>
          {state === "done" && result && result.file_count > 0 && (
            <div className="text-xs text-[var(--color-mac-secondary)] mt-0.5">{result.file_count} 个文件</div>
          )}
        </div>
        {hasData && (
          <button
            onClick={() => setOpen((v) => !v)}
            className="text-[var(--color-mac-secondary)] hover:text-[var(--color-mac-text)] shrink-0 transition-transform"
            style={{ transform: open ? "rotate(180deg)" : "none" }}
          >
            <ChevronDown size={14} />
          </button>
        )}
      </div>
      {open && result && <FileTree entries={result.top_paths} maxVisible={10} />}
    </div>
  );
}
