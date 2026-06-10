import { useState } from "react";
import { formatBytes } from "../lib/tauri";
import type { PathEntry } from "../types";

interface Props {
  entries: PathEntry[];
  maxVisible?: number;
}

export function FileTree({ entries, maxVisible = 10 }: Props) {
  const [expanded, setExpanded] = useState(false);
  const visible = expanded ? entries : entries.slice(0, maxVisible);
  const hasMore = entries.length > maxVisible;

  return (
    <div className="mt-2 space-y-0.5">
      {visible.map((entry, i) => (
        <div
          key={i}
          className="flex items-center justify-between px-2 py-1 rounded text-xs
                     text-[var(--color-mac-secondary)] hover:bg-[var(--color-mac-border)]"
        >
          <span className="truncate max-w-[220px]" title={entry.path}>
            {entry.path.split("/").pop() || entry.path}
          </span>
          <span className="ml-2 shrink-0">{formatBytes(entry.size_bytes)}</span>
        </div>
      ))}
      {hasMore && (
        <button
          onClick={() => setExpanded((v) => !v)}
          className="w-full text-left px-2 py-1 text-xs text-[var(--color-mac-blue)]
                     hover:bg-[var(--color-mac-border)] rounded"
        >
          {expanded ? "收起" : `查看全部 ${entries.length} 项`}
        </button>
      )}
    </div>
  );
}
