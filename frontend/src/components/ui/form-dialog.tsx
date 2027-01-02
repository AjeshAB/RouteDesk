"use client";

import { type LucideIcon, X } from "lucide-react";
import type { ReactNode } from "react";

import { Button } from "./button";
import { Dialog } from "./dialog";
import { ErrorAlert } from "./error-alert";
import { labelIcon } from "./label-icon";

interface FormDialogProps {
  title: string;
  /** Names the action, such as "Add contact". */
  submitLabel: string;
  /** Icon of the submit button, when the one its label suggests does not fit. */
  submitIcon?: LucideIcon;
  isBusy: boolean;
  /** Something is missing that the browser cannot check, so it cannot be sent. */
  isIncomplete?: boolean;
  error: unknown;
  /** For forms with several inputs next to each other. */
  isWide?: boolean;
  onSubmit: () => void;
  onClose: () => void;
  children: ReactNode;
}

/** A short form in a window on top of the page. */
export function FormDialog({
  title,
  submitLabel,
  submitIcon,
  isBusy,
  isIncomplete = false,
  error,
  isWide,
  onSubmit,
  onClose,
  children,
}: FormDialogProps) {
  return (
    <Dialog title={title} onClose={onClose} isWide={isWide}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit();
        }}
        className="flex flex-col gap-4"
      >
        {children}
        <ErrorAlert error={error} />
        <div className="flex justify-end gap-2">
          <Button icon={X} onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            look="primary"
            icon={submitIcon ?? labelIcon(submitLabel)}
            isBusy={isBusy}
            disabled={isIncomplete}
          >
            {submitLabel}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
