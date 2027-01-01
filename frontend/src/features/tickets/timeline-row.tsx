"use client";

import { Button } from "@/components/ui/button";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { useFieldLabels } from "@/features/fields/use-field-labels";
import { ChangeList } from "@/features/history/change-list";
import { describeChanges } from "@/features/history/describe-change";
import type { TicketEntry, TimelineItem } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

interface TimelineRowProps {
  item: TimelineItem;
  canEdit: boolean;
  onCorrect: (entry: TicketEntry) => void;
}

/** One line of the timeline. What people wrote stands out from mere changes. */
export function TimelineRow({ item, canEdit, onCorrect }: TimelineRowProps) {
  const me = useCurrentUser().id;
  const labels = useFieldLabels("ticket");
  const name = item.actor_name ?? "RouteDesk itself or a removed account";
  const time = (
    <span className="text-ink-muted ml-2 text-sm">
      {formatDateTime(item.created_at)}
    </span>
  );
  const { entry, change } = item;

  if (entry) {
    return (
      <li className="rounded-control bg-warn-soft/50 p-4">
        <div className="flex flex-wrap items-start justify-between gap-x-3">
          <p>
            <strong className="font-semibold">
              {entry.type_name ?? "Note"}
            </strong>{" "}
            by {name}
            {time}
          </p>
          {canEdit && entry.author_id === me && (
            <Button
              look="quiet"
              className="-my-2"
              onClick={() => onCorrect(entry)}
            >
              Correct
            </Button>
          )}
        </div>
        <p className="mt-1 break-words whitespace-pre-line">{entry.body}</p>
        {(entry.duration_minutes || entry.edited_at) && (
          <p className="text-ink-soft mt-1 text-sm">
            {[
              entry.duration_minutes && `Took ${entry.duration_minutes} min.`,
              entry.edited_at &&
                `Corrected ${formatDateTime(entry.edited_at)}.`,
            ]
              .filter(Boolean)
              .join(" ")}
          </p>
        )}
      </li>
    );
  }
  const isNew = change?.action === "created";
  return (
    <li className="px-4 py-1">
      <p>
        <strong className="font-semibold">
          {isNew ? "Raised" : "Changed"}
        </strong>{" "}
        by {name}
        {time}
      </p>
      {/* The page shows what a new ticket says. */}
      {!isNew && (
        <ChangeList changes={describeChanges(change?.changes, labels)} />
      )}
    </li>
  );
}
