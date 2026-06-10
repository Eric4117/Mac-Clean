import * as Dialog from "@radix-ui/react-dialog";
import { TriangleAlert } from "lucide-react";
import { formatBytes } from "../lib/tauri";

interface Props {
  open: boolean;
  totalBytes: number;
  itemCount: number;
  onConfirm: () => void;
  onCancel: () => void;
}

export function CleanConfirmDialog({ open, totalBytes, itemCount, onConfirm, onCancel }: Props) {
  return (
    <Dialog.Root open={open}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 bg-black/20 backdrop-blur-sm z-10" />
        <Dialog.Content className="fixed z-20 left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2
                                   w-80 rounded-2xl bg-white border border-[var(--color-mac-border)]
                                   p-6 shadow-xl">
          <div className="flex flex-col items-center text-center mb-5">
            <div className="w-12 h-12 rounded-full bg-orange-100 flex items-center justify-center mb-3">
              <TriangleAlert size={22} className="text-orange-500" />
            </div>
            <Dialog.Title className="text-base font-semibold text-[var(--color-mac-text)]">
              确认清理
            </Dialog.Title>
            <Dialog.Description className="text-sm text-[var(--color-mac-secondary)] mt-1.5">
              将永久删除{" "}
              <span className="font-medium text-[var(--color-mac-text)]">{itemCount} 个类别</span>
              {" "}共{" "}
              <span className="font-semibold text-[var(--color-mac-blue)]">{formatBytes(totalBytes)}</span>
              {" "}的文件。
              <br />
              <span className="text-orange-500 text-xs mt-1 block">文件不会进入废纸篓，操作不可撤销。</span>
            </Dialog.Description>
          </div>
          <div className="flex gap-2">
            <button
              onClick={onCancel}
              className="flex-1 py-2 rounded-lg border border-[var(--color-mac-border)] text-sm
                         text-[var(--color-mac-text)] hover:bg-[var(--color-mac-bg)] transition-colors"
            >
              取消
            </button>
            <button
              onClick={onConfirm}
              className="flex-1 py-2 rounded-lg bg-[#ff3b30] hover:bg-[#d93026] text-sm text-white
                         font-medium transition-colors"
            >
              立即清理
            </button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
