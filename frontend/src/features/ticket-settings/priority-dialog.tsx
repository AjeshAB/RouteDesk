"use client";

import type { ItemDialogProps } from "@/components/ui/settings-list";
import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type {
  TicketColour,
  TicketPriority,
  TicketPriorityInput,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { COLOUR_OPTIONS } from "./colour-options";
import { PositionField } from "./position-field";
import { useSaveTicketPriority } from "./use-save-ticket-priority";

/** Name, colour and place of a priority. */
export function PriorityDialog({
  item,
  nextPosition,
  onClose,
}: ItemDialogProps<TicketPriority>) {
  const save = useSaveTicketPriority(item?.id);
  const [values, setValue] = useFormState<TicketPriorityInput>(
    item ?? {
      name: "",
      colour: "grey",
      position: nextPosition,
      is_active: true,
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New priority"}
      submitLabel={item ? "Save changes" : "Add priority"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <SelectField
        label="Colour"
        options={COLOUR_OPTIONS}
        value={values.colour}
        onChange={(colour) => setValue("colour", colour as TicketColour)}
      />
      <PositionField
        value={values.position}
        onChange={(position) => setValue("position", position)}
      />
      <Checkbox
        label="In use"
        description="Unticking hides it from forms. Tickets that have it keep it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
