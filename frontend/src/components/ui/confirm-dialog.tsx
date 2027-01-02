"use client";

import { X } from "lucide-react";
import type { ReactNode } from "react";

import { Button } from "./button";
import { Dialog } from "./dialog";
import { ErrorAlert } from "./error-alert";
import { labelIcon } from "./label-icon";

interface ConfirmDialogProps {
  title: string;
  /** What will happen, in a sentence or two. */
  children: ReactNode;
  /** Names the action, such as "Delete role". Never just "OK". */
  confirmLabel: string;
  isBusy: boolean;
  error: unknown;
  onConfirm: () => void;
  onClose: () => void;
}

/** Asks before doing something that is hard to undo. */
export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  isBusy,
  error,
  onConfirm,
  onClose,
}: ConfirmDialogProps) {
  return (
    <Dialog title={title} onClose={onClose}>
      <div className="flex flex-col gap-5">
        <div>{children}</div>
        <ErrorAlert error={error} />
        <div className="flex justify-end gap-2">
          <Button icon={X} onClick={onClose}>
            Cancel
          </Button>
          <Button
            look="danger"
            icon={labelIcon(confirmLabel)}
            isBusy={isBusy}
            onClick={onConfirm}
          >
            {confirmLabel}
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
