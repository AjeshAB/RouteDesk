"use client";

import { FileText, Image as ImageIcon, Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { StoredFile } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { formatFileSize } from "@/lib/format/file-size";

import { AUDIENCES } from "./audiences";
import { useDeleteFile } from "./use-delete-file";

const PICTURES: StoredFile["format"][] = ["jpeg", "png", "webp", "heic"];

/** One file. Its name opens it in a new tab, or downloads it. */
export function FileRow({
  file,
  canEdit,
  onEdit,
}: {
  file: StoredFile;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteFile(file.id);
  const isStaff = useCurrentUser().portal === "operations";
  const Icon = PICTURES.includes(file.format) ? ImageIcon : FileText;
  const audience = AUDIENCES.find((item) => item.value === file.audience);
  return (
    <li className="border-line flex flex-wrap items-start justify-between gap-3 border-t pt-3">
      <div className="flex min-w-0 gap-3">
        <Icon
          size={20}
          className="text-ink-muted mt-0.5 shrink-0"
          aria-hidden
        />
        <div className="min-w-0">
          <p className="flex flex-wrap items-center gap-2">
            {/* Not a page of ours, so a plain link. */}
            <a
              href={`/api/files/${file.id}/content`}
              target="_blank"
              rel="noreferrer"
              className="text-brand font-semibold break-all underline-offset-4 hover:underline"
            >
              {file.name}
            </a>
            {file.type_name && <Badge>{file.type_name}</Badge>}
            {isStaff && audience && (
              <Badge tone={file.audience === "customer" ? "info" : "neutral"}>
                {audience.badge}
              </Badge>
            )}
          </p>
          <p className="text-ink-muted text-sm">
            {[
              formatFileSize(file.size_bytes),
              formatDateTime(file.created_at),
              file.uploaded_by_name && `by ${file.uploaded_by_name}`,
            ]
              .filter(Boolean)
              .join(", ")}
          </p>
          {file.note && <p className="text-ink-soft">{file.note}</p>}
        </div>
      </div>
      {canEdit && (
        <div className="flex gap-2">
          <Button
            icon={Pencil}
            onClick={onEdit}
            aria-label={`Edit file ${file.name}`}
          >
            Edit
          </Button>
          <DeleteButton noun="file" name={file.name} removal={removal}>
            The file is removed for everyone. This cannot be undone.
          </DeleteButton>
        </div>
      )}
    </li>
  );
}
