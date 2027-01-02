"use client";

import { Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { useFieldLabels } from "@/features/fields/use-field-labels";
import { ChangeList } from "@/features/history/change-list";
import { describeChanges } from "@/features/history/describe-change";
import { STAGES } from "@/features/links/link-stage";
import { describeEmails } from "@/features/ticket-emails/describe-emails";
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
  const name = item.rule_name
    ? `the rule “${item.rule_name}”`
    : (item.actor_name ?? "RouteDesk itself or a removed account");
  const time = (
    <span className="text-ink-muted ml-2 text-sm">
      {formatDateTime(item.created_at)}
    </span>
  );
  const { entry, change, step, alert } = item;
  const emails = entry ? describeEmails(entry.emails) : "";

  if (entry) {
    return (
      <li
        className={`rounded-control p-4 ${entry.is_public ? "bg-brand-soft/60" : "bg-warn-soft/50"}`}
      >
        <div className="flex flex-wrap items-start justify-between gap-x-3">
          <p>
            <strong className="font-semibold">
              {entry.type_name ?? (entry.is_public ? "Reply" : "Note")}
            </strong>{" "}
            by {name}
            {entry.sender && " by email"}
            {time}
            {entry.is_public && (
              <span className="ml-2">
                <Badge tone="info">
                  {entry.is_from_customer
                    ? "From the customer"
                    : "Customer sees it"}
                </Badge>
              </span>
            )}
          </p>
          {canEdit && entry.author_id === me && (
            <Button
              icon={Pencil}
              look="quiet"
              className="-my-2"
              onClick={() => onCorrect(entry)}
            >
              Correct
            </Button>
          )}
        </div>
        <p className="mt-1 break-words whitespace-pre-line">{entry.body}</p>
        {(entry.duration_minutes || entry.edited_at || emails) && (
          <p className="text-ink-soft mt-1 text-sm">
            {[
              entry.duration_minutes && `Took ${entry.duration_minutes} min.`,
              entry.edited_at &&
                `Corrected ${formatDateTime(entry.edited_at)}.`,
              emails,
            ]
              .filter(Boolean)
              .join(" ")}
          </p>
        )}
      </li>
    );
  }
  if (step) {
    return (
      <li className="px-4 py-1">
        <p>
          <strong className="font-semibold">
            Link: {STAGES[step.to_stage].label}
          </strong>{" "}
          by {name}
          {time}
        </p>
        {step.note && (
          <p className="text-ink-soft text-sm whitespace-pre-line">
            {step.note}
          </p>
        )}
      </li>
    );
  }
  if (alert) {
    return (
      <li className="px-4 py-1">
        <p>
          <strong className="font-semibold">Alert:</strong> {alert}
          {time}
        </p>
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
