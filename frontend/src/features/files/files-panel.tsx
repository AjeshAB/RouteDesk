"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { RecordOwner, StoredFile } from "@/lib/api/generated";

import { FileDialog } from "./file-dialog";
import { FileRow } from "./file-row";
import { isStaffOnly } from "./is-staff-only";
import { UploadDialog } from "./upload-dialog";
import { useFiles } from "./use-files";

/** Photos, invoices and other files of a record. */
export function FilesPanel({
  owner,
  canEdit,
  canAdd = canEdit,
}: {
  owner: RecordOwner;
  canEdit: boolean;
  /** For those who can add files, but not change them. */
  canAdd?: boolean;
}) {
  const files = useFiles(owner);
  const [isAdding, setIsAdding] = useState(false);
  const [editing, setEditing] = useState<StoredFile | null>(null);
  return (
    <Panel
      title="Files"
      actions={
        canAdd && (
          <Button icon={Plus} onClick={() => setIsAdding(true)}>
            Add files
          </Button>
        )
      }
    >
      <ErrorAlert error={files.error} />
      {files.isPending && <Loading />}
      {files.data?.length === 0 && (
        <p className="text-ink-muted">No files yet.</p>
      )}
      {files.data && files.data.length > 0 && (
        <ul className="flex flex-col gap-3">
          {files.data.map((file) => (
            <FileRow
              key={file.id}
              file={file}
              canEdit={canEdit}
              onEdit={() => setEditing(file)}
            />
          ))}
        </ul>
      )}
      {isAdding && (
        <UploadDialog owner={owner} onClose={() => setIsAdding(false)} />
      )}
      {editing && (
        <FileDialog
          file={editing}
          isStaffOnly={isStaffOnly(owner.kind)}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
