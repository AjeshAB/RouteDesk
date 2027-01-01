"use client";

import type { ReactNode } from "react";

import { ConfirmDialog } from "./confirm-dialog";

/** What is removed, and how. */
export interface Deletion {
  /** What is removed, in lower case, such as "project". */
  noun: string;
  /** Which one, so that nobody removes the wrong one. */
  name: string;
  /** What else disappears, or why it may be refused. */
  children: ReactNode;
  /** The request that removes it. */
  removal: {
    isPending: boolean;
    error: unknown;
    reset: () => void;
    mutate: (input: void, options: { onSuccess: () => void }) => void;
  };
  onDeleted?: () => void;
}

/** Asks before a record is removed, and removes it. */
export function DeleteDialog({
  noun,
  name,
  children,
  removal,
  onDeleted,
  onClose,
}: Deletion & { onClose: () => void }) {
  return (
    <ConfirmDialog
      title={`Delete ${name}?`}
      confirmLabel={`Delete ${noun}`}
      isBusy={removal.isPending}
      error={removal.error}
      onClose={onClose}
      onConfirm={() =>
        removal.mutate(undefined, {
          onSuccess: () => {
            onClose();
            onDeleted?.();
          },
        })
      }
    >
      <p>{children}</p>
    </ConfirmDialog>
  );
}
