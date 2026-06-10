import { useState } from "react";
import * as Collapsible from "@radix-ui/react-collapsible";
import { ChevronDown, Settings, MonitorSmartphone, Globe, Code2, Package, Cpu, MoreHorizontal } from "lucide-react";
import { formatBytes } from "../lib/tauri";

const GROUP_ICONS: Record<string, React.ReactNode> = {
  "系统 & 日志":  <Settings size={16} />,
  "应用缓存":     <MonitorSmartphone size={16} />,
  "浏览器":       <Globe size={16} />,
  "Apple 开发工具": <Code2 size={16} />,
  "包管理器":     <Package size={16} />,
  "IDE":          <Cpu size={16} />,
  "其他":         <MoreHorizontal size={16} />,
};

interface Props {
  title: string;
  totalBytes?: number;
  selectedBytes?: number;
  children: React.ReactNode;
  defaultOpen?: boolean;
}

export function CategoryGroup({ title, totalBytes, selectedBytes, children, defaultOpen = true }: Props) {
  const [open, setOpen] = useState(defaultOpen);
  const icon = GROUP_ICONS[title] ?? <Settings size={16} />;

  return (
    <Collapsible.Root open={open} onOpenChange={setOpen} className="mb-3">
      <div className="rounded-xl overflow-hidden border border-[var(--color-mac-border)] bg-[var(--color-mac-card)] shadow-sm">
        {/* Group header */}
        <Collapsible.Trigger className="w-full flex items-center gap-3 px-4 py-3 bg-[#f8f8fa] border-b border-[var(--color-mac-border)] hover:bg-[#f0f0f5] transition-colors">
          <span className="text-[var(--color-mac-blue)]">{icon}</span>
          <span className="text-sm font-semibold text-[var(--color-mac-text)] flex-1 text-left">{title}</span>
          {totalBytes !== undefined && totalBytes > 0 && (
            <span className="text-xs text-[var(--color-mac-secondary)]">
              共 {formatBytes(totalBytes)}
              {selectedBytes !== undefined && selectedBytes > 0 && (
                <span className="text-[var(--color-mac-blue)] ml-1">
                  ，已选择 {formatBytes(selectedBytes)}
                </span>
              )}
            </span>
          )}
          <ChevronDown
            size={14}
            className={`text-[var(--color-mac-secondary)] transition-transform ${open ? "" : "-rotate-90"}`}
          />
        </Collapsible.Trigger>

        {/* Category rows */}
        <Collapsible.Content>
          {children}
        </Collapsible.Content>
      </div>
    </Collapsible.Root>
  );
}
