"use client";

import { PropertyList } from "@/components/ui/property-list";
import { SideSection } from "@/components/ui/side-section";
import type { Ticket } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { TimeBadge } from "./time-badge";

/** By when a ticket needs its first reply and has to be done. */
export function TimesPanel({ ticket }: { ticket: Ticket }) {
  const { times, resolved_at: doneAt } = ticket;
  const { first_reply_due_at: replyDue, first_replied_at: repliedAt } = times;
  const { resolution_due_at: due } = times;
  // Without a target, there is nothing to say.
  if (!replyDue && !due) return null;
  const isLate = (by: string, at: string) => new Date(at) > new Date(by);
  return (
    <SideSection title="Time" actions={<TimeBadge times={times} />}>
      {!times.state && !doneAt && (
        <p className="text-ink-muted text-sm">
          The clock stands still while the ticket is waiting.
        </p>
      )}
      <PropertyList
        properties={[
          {
            label: "First reply due",
            value: replyDue && !repliedAt ? formatDateTime(replyDue) : null,
          },
          {
            label: "First reply",
            value:
              replyDue &&
              repliedAt &&
              `${formatDateTime(repliedAt)}, ${isLate(replyDue, repliedAt) ? "late" : "on time"}`,
          },
          {
            label: "Due",
            value: due && formatDateTime(due),
          },
          {
            label: "Done",
            value:
              due &&
              doneAt &&
              `${formatDateTime(doneAt)}, ${isLate(due, doneAt) ? "late" : "on time"}`,
          },
        ]}
      />
    </SideSection>
  );
}
