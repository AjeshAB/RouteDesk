"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import type { ItemDialogProps } from "@/components/ui/settings-list";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { SavedReply, SavedReplyInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { PLACEHOLDER_HINT } from "./placeholder-hint";
import { useSaveSavedReply } from "./use-save-saved-reply";

/** Name and text of a ready-made answer. */
export function SavedReplyDialog({
  item,
  onClose,
}: ItemDialogProps<SavedReply>) {
  const save = useSaveSavedReply(item?.id);
  const [values, setValue] = useFormState<SavedReplyInput>(
    item ?? { name: "", body: "" },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New saved reply"}
      submitLabel={item ? "Save changes" : "Add saved reply"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        hint="Only staff see it."
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <TextAreaField
        label="Text"
        hint={PLACEHOLDER_HINT}
        required
        rows={8}
        error={error?.fields.body}
        value={values.body}
        onChange={(body) => setValue("body", body)}
      />
    </FormDialog>
  );
}
