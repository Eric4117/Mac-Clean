import { useState } from "react";
import { Folder, FileText, ChevronDown } from "lucide-react";
import { formatBytes } from "../lib/tauri";
import type { PathEntry } from "../types";

interface Props {
  entries: PathEntry[];
  maxVisible?: number;
}

function isDir(path: string): boolean {
  // Heuristic: no extension or known dir names
  const name = path.split("/").pop() ?? "";
  return !name.includes(".") || name.startsWith(".");
}

export function FileTree({ entries, maxVisible = 8 }: Props) {
  const [expanded, setExpanded] = useState(false);
  const visible = expanded ? entries : entries.slice(0, maxVisible);
  const hasMore = entries.length > maxVisible;

  return (
    <div>
      {visible.map((entry, i) => {
        const name = entry.path.split("/").pop() || entry.path;
        const dir = isDir(entry.path);
        return (
          <div
            key={i}
            className="flex items-center gap-3 px-8 py-2 border-b border-[var(--color-mac-border)] last:border-b-0
                       hover:bg-[#f0f0f5] transition-colors"
          >
            {/* Icon */}
            {dir
              ? <Folder size={15} className="text-[#007aff] shrink-0" />
              : <FileText size={15} className="text-[var(--color-mac-secondary)] shrink-0" />
            }

            {/* Name + path */}
            <div className="flex-1 min-w-0">
              <span className="text-sm text-[var(--color-mac-text)] truncate block">{name}</span>
              <span className="text-xs text-[var(--color-mac-secondary)] truncate block" title={entry.path}>
                {entry.path}
              </span>
            </div>

            {/* Size */}
            <span className="text-sm text-[var(--color-mac-secondary)] shrink-0 ml-2">
              {formatBytes(entry.size_bytes)}
            </span>
          </div>
        );
      })}
      {hasMore && (
        <button
          onClick={() => setExpanded((v) => !v)}
          className="w-full flex items-center gap-1 justify-center py-2 text-xs text-[var(--color-mac-blue)]
                     hover:bg-[#f0f0f5] transition-colors"
        >
          <ChevronDown size={12} className={expanded ? "rotate-180" : ""} />
          {expanded ? "收起" : `查看全部 ${entries.length} 项`}
        </button>
      )}
    </div>
  );
}
