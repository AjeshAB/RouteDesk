"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { ListKey, ListOption } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

import { useSaveListOption } from "./use-save-list-option";

interface ListOptionDialogProps {
  list: ListKey;
  /** The choice to change. Leave out to add one. */
  option?: ListOption;
  /** Where a new choice goes. */
  nextPosition: number;
  onClose: () => void;
}

/** Name, place and status of a choice. */
export function ListOptionDialog({
  list,
  option,
  nextPosition,
  onClose,
}: ListOptionDialogProps) {
  const save = useSaveListOption(list, option?.id);
  const [values, setValue] = useFormState({
    label: option?.label ?? "",
    position: option?.position ?? nextPosition,
    is_active: option?.is_active ?? true,
    is_single: option?.is_single ?? false,
  });
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={option ? `Edit ${option.label}` : "New choice"}
      submitLabel={option ? "Save changes" : "Add choice"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        required
        error={error?.fields.label}
        value={values.label}
        onChange={(label) => setValue("label", label)}
      />
      <TextField
        label="Position"
        hint="Lower numbers come first."
        type="number"
        required
        error={error?.fields.position}
        value={values.position}
        onChange={(text) => setValue("position", toNumber(text) ?? 0)}
      />
      {list === "link_role" && (
        <Checkbox
          label="Only one per location"
          description="A location can then have a single running link with this role."
          isChecked={values.is_single}
          onChange={(isSingle) => setValue("is_single", isSingle)}
        />
      )}
      <Checkbox
        label="Offer this choice"
        description="Unticking hides it from forms. Records that use it keep it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
