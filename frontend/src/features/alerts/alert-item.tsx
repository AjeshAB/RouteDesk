"use client";

import { Hand } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { TextLink } from "@/components/ui/text-link";
import type { Alert } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { alertPath } from "./alert-path";
import { useTakeAlert } from "./use-take-alert";

/** One alert, with a button to say that you take care of it. */
export function AlertItem({ alert }: { alert: Alert }) {
  const take = useTakeAlert(alert.id);
  return (
    <li className="border-line flex flex-wrap items-start gap-3 border-t py-3">
      <div className="min-w-60 flex-1">
        <p className="flex flex-wrap items-center gap-2">
          <TextLink href={alertPath(alert)}>{alert.subject}</TextLink>
          {alert.closed_at ? (
            <Badge>Over</Badge>
          ) : (
            !alert.is_read && <Badge tone="bad">New</Badge>
          )}
        </p>
        <p className="text-ink-muted text-sm">
          {formatDateTime(alert.opened_at)}
          {alert.closed_at && `, over since ${formatDateTime(alert.closed_at)}`}
        </p>
        {/* What happened, then the records it is about, each on a line of its own. */}
        {alert.message.split("\n\n").map((part, index) => (
          <p
            key={index}
            className="text-ink-soft mt-1 flex flex-wrap gap-x-4 text-pretty"
          >
            {part.split("\n").map((line) => (
              <span key={line}>{line}</span>
            ))}
          </p>
        ))}
        <ErrorAlert error={take.error} />
      </div>
      {alert.taken_at ? (
        <p className="text-ink-muted text-sm">
          {alert.taken_by_name ?? "A removed account"} takes care of it
        </p>
      ) : (
        !alert.closed_at && (
          <Button
            icon={Hand}
            isBusy={take.isPending}
            aria-label={`I take care of: ${alert.subject}`}
            onClick={() => take.mutate()}
          >
            I take care of it
          </Button>
        )
      )}
    </li>
  );
}
