"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type {
  FieldType,
  RecordField,
  RecordFieldGroup,
  RecordKind,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { FieldRuleInputs } from "./field-rule-inputs";
import { FIELD_TYPES } from "./field-types";
import { useSaveCustomField } from "./use-save-custom-field";

/** The heading for fields that fit under none of the others. */
const EXTRA_GROUP = { key: "extra", label: "Other details" };

interface CustomFieldDialogProps {
  record: RecordKind;
  /** Every heading of this kind of record. */
  groups: RecordFieldGroup[];
  /** The field to change. Leave out to add one. */
  field?: RecordField;
  onClose: () => void;
}

/** Adds or changes a field of your own. */
export function CustomFieldDialog({
  record,
  groups,
  field,
  onClose,
}: CustomFieldDialogProps) {
  const save = useSaveCustomField(record, field?.custom_id);
  const group = groups.find((item) => field && item.fields.includes(field));
  const [values, setValue] = useFormState({
    type: field?.type ?? ("text" as FieldType),
    label: field?.label ?? "",
    group_key: group?.key ?? EXTRA_GROUP.key,
    unit: field?.unit ?? "",
    options: field?.options.join("\n") ?? "",
    is_internal: field?.is_internal ?? false,
    rule: field?.rule ?? { is_shown: true, required_from: null },
  });
  const error = save.error ? ApiError.from(save.error) : null;
  const headings = [
    ...groups.filter((item) => item.key !== EXTRA_GROUP.key),
    EXTRA_GROUP,
  ];

  function submit() {
    const { type, options, ...rest } = values;
    save.mutate(
      { type, field: { ...rest, options: options.split("\n") } },
      { onSuccess: onClose },
    );
  }

  return (
    <FormDialog
      title={field ? `Edit ${field.label}` : "New field"}
      submitLabel={field ? "Save changes" : "Add field"}
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <TextField
        label="Name"
        required
        error={error?.fields.label}
        value={values.label}
        onChange={(label) => setValue("label", label)}
      />
      {/* Stored values would not fit another type. */}
      {!field && (
        <SelectField
          label="Type"
          hint="This cannot be changed later."
          options={Object.entries(FIELD_TYPES).map(([value, label]) => ({
            value,
            label,
          }))}
          value={values.type}
          onChange={(type) => setValue("type", type as FieldType)}
        />
      )}
      {values.type === "choice" && (
        <TextAreaField
          label="Choices"
          hint="Write one on each line."
          required
          error={error?.fields.options}
          value={values.options}
          onChange={(options) => setValue("options", options)}
        />
      )}
      {values.type === "number" && (
        <TextField
          label="Unit"
          hint="For example: m, kg or hours. You can leave this empty."
          error={error?.fields.unit}
          value={values.unit}
          onChange={(unit) => setValue("unit", unit)}
        />
      )}
      <SelectField
        label="Heading"
        hint="Where it stands on forms and pages."
        error={error?.fields.group_key}
        options={headings.map((item) => ({
          value: item.key,
          label: item.label,
        }))}
        value={values.group_key}
        onChange={(key) => setValue("group_key", key)}
      />
      <Checkbox
        label="Only for staff"
        description="Customers do not see this field."
        isChecked={values.is_internal}
        onChange={(isInternal) => setValue("is_internal", isInternal)}
      />
      <FieldRuleInputs
        record={record}
        value={values.rule}
        error={error?.fields.required_from}
        onChange={(rule) => setValue("rule", rule)}
      />
    </FormDialog>
  );
}
