"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { ApiError } from "@/lib/api/api-error";
import type { RecordField, RecordKind } from "@/lib/api/generated";

import { FieldRuleInputs } from "./field-rule-inputs";
import { useSetFieldRule } from "./use-set-field-rule";

interface BuiltInFieldDialogProps {
  record: RecordKind;
  field: RecordField;
  onClose: () => void;
}

/** Shows, hides or requires a field that comes with RouteDesk. */
export function BuiltInFieldDialog({
  record,
  field,
  onClose,
}: BuiltInFieldDialogProps) {
  const save = useSetFieldRule(record, field.key);
  const [rule, setRule] = useState(field.rule);
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={field.label}
      submitLabel="Save changes"
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(rule, { onSuccess: onClose })}
      onClose={onClose}
    >
      <FieldRuleInputs
        record={record}
        value={rule}
        error={error?.fields.required_from}
        onChange={setRule}
      />
    </FormDialog>
  );
}
