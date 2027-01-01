"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { FileInput, StoredFile } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { AboutFileFields } from "./about-file-fields";
import { useUpdateFile } from "./use-update-file";

/** Changes the name, type, audience or note of a file. */
export function FileDialog({
  file,
  isStaffOnly,
  onClose,
}: {
  file: StoredFile;
  /** Nobody else can see files of this record. */
  isStaffOnly: boolean;
  onClose: () => void;
}) {
  const update = useUpdateFile(file.id);
  const [values, setValue] = useFormState<FileInput>({
    name: file.name,
    type_id: file.type_id,
    audience: file.audience,
    note: file.note,
  });
  const error = update.error ? ApiError.from(update.error) : null;
  return (
    <FormDialog
      title={`Edit ${file.name}`}
      submitLabel="Save changes"
      isBusy={update.isPending}
      error={error}
      onSubmit={() => update.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <AboutFileFields
        value={values}
        errors={error?.fields}
        isStaffOnly={isStaffOnly}
        onChange={(name, value) =>
          setValue(name, value as FileInput[typeof name])
        }
      />
    </FormDialog>
  );
}
