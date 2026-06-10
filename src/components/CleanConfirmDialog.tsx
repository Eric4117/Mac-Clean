import * as Dialog from "@radix-ui/react-dialog";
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
        <Dialog.Overlay className="fixed inset-0 bg-black/50 backdrop-blur-sm z-10" />
        <Dialog.Content className="fixed z-20 left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 w-80 rounded-2xl bg-[var(--color-mac-card)] border border-[var(--color-mac-border)] p-6 shadow-2xl">
          <Dialog.Title className="text-base font-semibold text-[var(--color-mac-text)] mb-2">确认清理</Dialog.Title>
          <Dialog.Description className="text-sm text-[var(--color-mac-secondary)] mb-4">
            将永久删除{" "}
            <span className="text-[var(--color-mac-text)] font-medium">{itemCount} 个类别</span>
            {" "}共{" "}
            <span className="text-[var(--color-mac-blue)] font-semibold">{formatBytes(totalBytes)}</span>
            {" "}的文件。
            <br />
            <span className="text-yellow-400 text-xs mt-1 block">此操作不可撤销，文件不会进入废纸篓。</span>
          </Dialog.Description>
          <div className="flex gap-2">
            <button
              onClick={onCancel}
              className="flex-1 py-2 rounded-lg border border-[var(--color-mac-border)] text-sm text-[var(--color-mac-text)] hover:bg-[var(--color-mac-border)] transition-colors"
            >取消</button>
            <button
              onClick={onConfirm}
              className="flex-1 py-2 rounded-lg bg-red-500 hover:bg-red-600 text-sm text-white font-medium transition-colors"
            >清理</button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
