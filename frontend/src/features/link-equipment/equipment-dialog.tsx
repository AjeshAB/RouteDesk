"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { DetailsForm } from "@/features/fields/details-form";
import { ListOptionSelect } from "@/features/lists/list-option-select";
import { ApiError } from "@/lib/api/api-error";
import type { Equipment, EquipmentInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSaveEquipment } from "./use-save-equipment";

/** Type, serial number and other details of a device. */
export function EquipmentDialog({
  linkId,
  equipment,
  onClose,
}: {
  linkId: string;
  /** The device to change. Leave out to add one. */
  equipment?: Equipment;
  onClose: () => void;
}) {
  const save = useSaveEquipment(linkId, equipment?.id);
  const [values, setValue] = useFormState<EquipmentInput>(
    equipment ?? { type_id: "" },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={equipment ? `Edit ${equipment.type_name}` : "New equipment"}
      submitLabel={equipment ? "Save changes" : "Add equipment"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <ListOptionSelect
        list="equipment_type"
        label="Type"
        required
        error={error?.fields.type_id}
        value={values.type_id}
        onChange={(id) => setValue("type_id", id ?? "")}
      />
      <DetailsForm
        record="equipment"
        value={values.details ?? {}}
        errors={error?.fields}
        onChange={(details) => setValue("details", details)}
      />
    </FormDialog>
  );
}
