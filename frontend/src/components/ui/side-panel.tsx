"use client";

import { X } from "lucide-react";
import { useEffect, useId, useRef, type ReactNode } from "react";

interface SidePanelProps {
  title: string;
  onClose: () => void;
  /** Stays at the bottom while the content scrolls, for example a link onwards. */
  footer?: ReactNode;
  children: ReactNode;
}

/**
 * A panel that slides in from the right edge, over the page. Show it by
 * rendering it.
 *
 * Built on the browser's own dialog, like `Dialog`, which keeps the keyboard
 * inside, closes on Escape and returns focus afterwards. A click on the shade
 * beside it closes it too. On narrow screens it takes the whole width.
 */
export function SidePanel({
  title,
  onClose,
  footer,
  children,
}: SidePanelProps) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);

  return (
    <dialog
      ref={ref}
      aria-labelledby={titleId}
      onCancel={(event) => {
        // Let React remove the panel, so its state cannot disagree with ours.
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        // The content fills the whole dialog, so only the shade is the dialog itself.
        if (event.target === event.currentTarget) onClose();
      }}
      className="side-panel-motion border-line bg-panel text-ink backdrop:bg-shade sm:rounded-l-panel m-0 ml-auto h-dvh max-h-none w-[min(28rem,100vw)] max-w-none border-l p-0"
    >
      <div className="flex h-full flex-col">
        <div className="border-line flex items-center justify-between gap-3 border-b px-5 py-3">
          <h2 id={titleId} className="text-xl font-semibold">
            {title}
          </h2>
          <button
            type="button"
            aria-label="Close"
            title="Close"
            onClick={onClose}
            className="text-ink-muted hover:bg-well hover:text-ink grid size-11 shrink-0 place-items-center rounded-[10px] lg:size-9"
          >
            <X size={18} aria-hidden />
          </button>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-3">
          {children}
        </div>
        {footer && (
          <div className="border-line border-t px-5 py-3">{footer}</div>
        )}
      </div>
    </dialog>
  );
}
