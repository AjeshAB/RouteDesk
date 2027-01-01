"use client";

import { useState } from "react";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { useCan } from "@/features/auth/current-user-provider";
import { ApiError } from "@/lib/api/api-error";
import type { WallFilter, WallFilterSettings } from "@/lib/api/generated";

import { useSaveWallFilter } from "./use-save-wall-filter";

interface SaveFilterDialogProps {
  /** The filter to change. Leave out to save a new one. */
  filter?: WallFilter;
  settings: WallFilterSettings;
  onClose: () => void;
  onSaved: (filter: WallFilter) => void;
}

/** Names a filter of the wall and decides who can use it. */
export function SaveFilterDialog({
  filter,
  settings,
  onClose,
  onSaved,
}: SaveFilterDialogProps) {
  const save = useSaveWallFilter(filter?.id);
  const canShare = useCan("noc_wall.share_filters");
  const [name, setName] = useState(filter?.name ?? "");
  const [isShared, setIsShared] = useState(filter?.is_shared ?? false);
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={filter ? "Change saved filter" : "Save these filters"}
      submitLabel="Save filter"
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
        hint="Such as the team or the screen it is for."
        required
        maxLength={40}
        error={error?.fields.name}
        value={name}
        onChange={setName}
      />
      {canShare ? (
        <Checkbox
          label="Share with everyone who sees the wall"
          description="Others can then choose it, and people who share filters can change it. Otherwise only you see it."
          isChecked={isShared}
          onChange={setIsShared}
        />
      ) : (
        <p className="text-ink-muted">Only you will see this filter.</p>
      )}
    </FormDialog>
  );
}
