"use client";

import { useEffect, useId, useRef, type ReactNode } from "react";

interface DialogProps {
  title: string;
  onClose: () => void;
  /** For forms with several inputs next to each other. */
  isWide?: boolean;
  children: ReactNode;
}

/**
 * A window on top of the page. Show it by rendering it.
 *
 * Built on the browser's own dialog, which keeps the keyboard inside, closes on
 * Escape and returns focus afterwards.
 */
export function Dialog({
  title,
  onClose,
  isWide = false,
  children,
}: DialogProps) {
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
        // Let React remove the dialog, so its state cannot disagree with ours.
        event.preventDefault();
        onClose();
      }}
      className={`rounded-panel border-line bg-panel text-ink backdrop:bg-ink/40 m-auto border p-6 ${isWide ? "w-[min(54rem,calc(100vw-2rem))]" : "w-[min(34rem,calc(100vw-2rem))]"}`}
    >
      <h2 id={titleId} className="mb-4 text-xl font-semibold">
        {title}
      </h2>
      {children}
    </dialog>
  );
}
