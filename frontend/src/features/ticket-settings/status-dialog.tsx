"use client";

import type { ItemDialogProps } from "@/components/ui/settings-list";
import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useRecordFields } from "@/features/fields/use-record-fields";
import { ApiError } from "@/lib/api/api-error";
import type {
  StatusGroup,
  TicketColour,
  TicketStatus,
  TicketStatusInput,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { COLOUR_OPTIONS } from "./colour-options";
import { PositionField } from "./position-field";
import { STATUS_GROUPS } from "./status-groups";
import { useSaveTicketStatus } from "./use-save-ticket-status";

/** Name, meaning and demands of a status. */
export function TicketStatusDialog({
  item,
  nextPosition,
  onClose,
}: ItemDialogProps<TicketStatus>) {
  const save = useSaveTicketStatus(item?.id);
  const fields = useRecordFields("ticket").flatMap((group) => group.fields);
  const [values, setValue] = useFormState<TicketStatusInput>(
    item ?? {
      name: "",
      colour: "blue",
      group: "open",
      position: nextPosition,
      requires_note: false,
      is_active: true,
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New status"}
      submitLabel={item ? "Save changes" : "Add status"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        hint="For example: Waiting for ISP."
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <SelectField
        label="What it means"
        hint={STATUS_GROUPS[values.group].hint}
        error={error?.fields.group}
        options={Object.entries(STATUS_GROUPS).map(([value, { label }]) => ({
          value,
          label,
        }))}
        value={values.group}
        onChange={(group) => setValue("group", group as StatusGroup)}
      />
      <TextField
        label="Name for customers"
        hint="Used once customers see tickets. Leave empty for the same name."
        error={error?.fields.customer_name}
        value={values.customer_name}
        onChange={(name) => setValue("customer_name", name || null)}
      />
      <div className="grid gap-4 sm:grid-cols-2">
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
      </div>
      <Checkbox
        label="Ask for a note"
        description="Nobody can choose this status without saying why."
        isChecked={values.requires_note}
        onChange={(requiresNote) => setValue("requires_note", requiresNote)}
      />
      <OptionCheckboxes
        legend="Details that must be filled in"
        options={fields.map((field) => ({ id: field.key, name: field.label }))}
        value={values.required_fields ?? []}
        onChange={(keys) => setValue("required_fields", keys)}
      />
      <Checkbox
        label="In use"
        description="Unticking hides it from tickets. Those that have it keep it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
