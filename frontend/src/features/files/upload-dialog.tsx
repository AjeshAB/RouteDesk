"use client";

import { useState } from "react";

import { FileField } from "@/components/ui/file-field";
import { FormDialog } from "@/components/ui/form-dialog";
import { ApiError } from "@/lib/api/api-error";
import type { FileInput, RecordOwner } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";
import { useFormState } from "@/lib/use-form-state";

import { AboutFileFields } from "./about-file-fields";
import { ACCEPTED_ENDINGS } from "./accepted-files";
import { isStaffOnly } from "./is-staff-only";
import { useUploadFiles } from "./use-upload-files";

/** Adds one or more files to a record. */
export function UploadDialog({
  owner,
  onClose,
}: {
  owner: RecordOwner;
  onClose: () => void;
}) {
  const upload = useUploadFiles(owner);
  const [files, setFiles] = useState<File[]>([]);
  const [about, setAbout] = useFormState<Omit<FileInput, "name">>({
    audience: "staff",
  });
  const error = upload.error ? ApiError.from(upload.error) : null;

  function submit() {
    upload.mutate(
      {
        files,
        // An empty value in an address would not count as left out.
        about: {
          audience: about.audience,
          type_id: about.type_id || undefined,
          note: about.note || undefined,
        },
        onUploaded: (done) =>
          setFiles((waiting) => waiting.filter((file) => file !== done)),
      },
      { onSuccess: onClose },
    );
  }

  return (
    <FormDialog
      title="Add files"
      submitLabel={
        files.length > 0 ? `Upload ${plural(files.length, "file")}` : "Upload"
      }
      isBusy={upload.isPending}
      isIncomplete={files.length === 0}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <FileField
        label="Files"
        hint="Pictures, PDF, Word, Excel, CSV or text, up to 20 MB each. You can choose several."
        accept={ACCEPTED_ENDINGS}
        multiple
        disabled={upload.isPending}
        onPick={(picked) => {
          upload.reset();
          setFiles(picked);
        }}
      />
      {upload.isPending && (
        <p role="status" className="text-ink-muted">
          {`${plural(files.length, "file")} to go.`}
        </p>
      )}
      <AboutFileFields
        value={about}
        errors={error?.fields}
        isStaffOnly={isStaffOnly(owner.kind)}
        onChange={setAbout}
      />
    </FormDialog>
  );
}
