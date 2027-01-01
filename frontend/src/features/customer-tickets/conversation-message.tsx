import type { ReactNode } from "react";

import { formatDateTime } from "@/lib/format/date-time";

interface ConversationMessageProps {
  /** Who wrote it. */
  author: string;
  isFromStaff: boolean;
  at: string;
  editedAt?: string | null;
  children: ReactNode;
}

/** One message between the customer and support. */
export function ConversationMessage({
  author,
  isFromStaff,
  at,
  editedAt,
  children,
}: ConversationMessageProps) {
  return (
    <li
      className={`rounded-control max-w-[90%] p-4 ${isFromStaff ? "bg-brand-soft/60 self-start" : "bg-well self-end"}`}
    >
      <p>
        <strong className="font-semibold">{author}</strong>
        <span className="text-ink-muted ml-2 text-sm">
          {formatDateTime(at)}
          {editedAt && `, corrected ${formatDateTime(editedAt)}`}
        </span>
      </p>
      <p className="mt-1 break-words whitespace-pre-line">{children}</p>
    </li>
  );
}
