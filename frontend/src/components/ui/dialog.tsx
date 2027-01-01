"use client";

import { useEffect, useId, useRef, type ReactNode } from "react";

import { classNames } from "@/lib/class-names";

interface DialogProps {
  title: string;
  onClose: () => void;
  /** For forms with several inputs next to each other. */
  isWide?: boolean;
  /** At the top, a window whose height changes does not jump. */
  placement?: "centre" | "top";
  children: ReactNode;
}

/**
 * A window on top of the page. Show it by rendering it.
 *
 * Built on the browser's own dialog, which keeps the keyboard inside, closes on
 * Escape and returns focus afterwards. It rises into place as it opens.
 */
export function Dialog({
  title,
  onClose,
  isWide = false,
  placement = "centre",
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
      className={classNames(
        "dialog-motion rounded-panel border-line bg-panel text-ink backdrop:bg-shade m-auto border p-6",
        placement === "top"
          ? "mt-[8vh] w-[min(44rem,calc(100vw-2rem))]"
          : isWide
            ? "w-[min(54rem,calc(100vw-2rem))]"
            : "w-[min(34rem,calc(100vw-2rem))]",
      )}
    >
      <h2 id={titleId} className="mb-4 text-xl font-semibold">
        {title}
      </h2>
      {children}
    </dialog>
  );
}
