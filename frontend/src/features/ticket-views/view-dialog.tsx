"use client";

import { useState } from "react";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { useCan } from "@/features/auth/current-user-provider";
import { ApiError } from "@/lib/api/api-error";
import type { TicketView } from "@/lib/api/generated";

import { useSaveTicketView } from "./use-save-ticket-view";
import type { ViewSettings } from "./view-settings";

interface ViewDialogProps {
  /** The view to change. Leave out to save a new one. */
  view?: TicketView;
  settings: ViewSettings;
  onClose: () => void;
  onSaved: (view: TicketView) => void;
}

/** Names a view and decides who sees it. */
export function ViewDialog({
  view,
  settings,
  onClose,
  onSaved,
}: ViewDialogProps) {
  const save = useSaveTicketView(view?.id);
  const canShare = useCan("tickets.share_views");
  const [name, setName] = useState(view?.name ?? "");
  const [isShared, setIsShared] = useState(view?.is_shared ?? false);
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={view ? "View settings" : "Save as a new view"}
      submitLabel="Save view"
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate(
          { name, is_shared: isShared, settings },
          { onSuccess: onSaved },
        )
      }
      onClose={onClose}
    >
      <TextField
        label="Name"
        required
        maxLength={40}
        error={error?.fields.name}
        value={name}
        onChange={setName}
      />
      {canShare ? (
        <Checkbox
          label="Share with all staff"
          description="Leads and Admins can then change it. Otherwise only you see it."
          isChecked={isShared}
          onChange={setIsShared}
        />
      ) : (
        <p className="text-ink-muted">Only you will see this view.</p>
      )}
    </FormDialog>
  );
}
