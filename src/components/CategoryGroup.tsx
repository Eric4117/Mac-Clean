import { useState } from "react";
import * as Collapsible from "@radix-ui/react-collapsible";
import { ChevronRight } from "lucide-react";

interface Props {
  title: string;
  children: React.ReactNode;
  defaultOpen?: boolean;
}

export function CategoryGroup({ title, children, defaultOpen = true }: Props) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <Collapsible.Root open={open} onOpenChange={setOpen} className="mb-4">
      <Collapsible.Trigger className="flex items-center gap-1.5 mb-2 w-full text-left group">
        <ChevronRight
          size={12}
          className="text-[var(--color-mac-secondary)] transition-transform group-data-[state=open]:rotate-90"
        />
        <span className="text-xs font-semibold text-[var(--color-mac-secondary)] uppercase tracking-wide">{title}</span>
      </Collapsible.Trigger>
      <Collapsible.Content>
        <div className="grid grid-cols-2 gap-2">{children}</div>
      </Collapsible.Content>
    </Collapsible.Root>
  );
}
