"use client";

import { useState, type ReactNode } from "react";

import { Button } from "./button";
import { ConfirmDialog } from "./confirm-dialog";

interface DeleteButtonProps {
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

/** A button that removes a record after asking. */
export function DeleteButton({
  noun,
  name,
  children,
  removal,
  onDeleted,
}: DeleteButtonProps) {
  const [isAsking, setIsAsking] = useState(false);
  return (
    <>
      <Button
        aria-label={`Delete ${noun} ${name}`}
        onClick={() => {
          removal.reset();
          setIsAsking(true);
        }}
      >
        Delete
      </Button>
      {isAsking && (
        <ConfirmDialog
          title={`Delete ${name}?`}
          confirmLabel={`Delete ${noun}`}
          isBusy={removal.isPending}
          error={removal.error}
          onClose={() => setIsAsking(false)}
          onConfirm={() =>
            removal.mutate(undefined, {
              onSuccess: () => {
                setIsAsking(false);
                onDeleted?.();
              },
            })
          }
        >
          <p>{children}</p>
        </ConfirmDialog>
      )}
    </>
  );
}
