"use client";

import type { ItemDialogProps } from "@/components/ui/settings-list";
import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type {
  TicketEntryType,
  TicketEntryTypeInput,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { PositionField } from "./position-field";
import { useSaveTicketEntryType } from "./use-save-ticket-entry-type";

/** Name and place of a kind of timeline entry. */
export function EntryTypeDialog({
  item,
  nextPosition,
  onClose,
}: ItemDialogProps<TicketEntryType>) {
  const save = useSaveTicketEntryType(item?.id);
  const [values, setValue] = useFormState<TicketEntryTypeInput>(
    item ?? {
      name: "",
      position: nextPosition,
      has_duration: false,
      is_active: true,
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New kind of entry"}
      submitLabel={item ? "Save changes" : "Add kind"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        hint="For example: Engineer visit."
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <PositionField
        value={values.position}
        onChange={(position) => setValue("position", position)}
      />
      <Checkbox
        label="Ask how long it took"
        isChecked={values.has_duration}
        onChange={(hasDuration) => setValue("has_duration", hasDuration)}
      />
      <Checkbox
        label="In use"
        description="Unticking hides it from the form. Older entries keep it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
