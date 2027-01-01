"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Panel } from "@/components/ui/panel";
import { isFilled } from "@/features/fields/is-filled";
import { useRecordFields } from "@/features/fields/use-record-fields";
import type { Ticket, TicketOptions, TicketStatus } from "@/lib/api/generated";

import { ColourBadge } from "./colour-badge";
import { nextStatuses } from "./next-statuses";
import { StatusDialog } from "./status-dialog";
import { useChangeTicketStatus } from "./use-change-ticket-status";

interface StatusPanelProps {
  ticket: Ticket;
  options: TicketOptions;
  canEdit: boolean;
}

/** Where a ticket stands, and a button for each status that can follow. */
export function StatusPanel({ ticket, options, canEdit }: StatusPanelProps) {
  const change = useChangeTicketStatus(ticket.id);
  const [asking, setAsking] = useState<TicketStatus | null>(null);
  const type = options.types.find((item) => item.id === ticket.type_id);
  const fields = useRecordFields("ticket", type?.hidden_fields).flatMap(
    (group) => group.fields,
  );
  const missingFor = (status: TicketStatus) =>
    fields.filter(
      (field) =>
        status.required_fields?.includes(field.key) &&
        !isFilled(field, ticket.details),
    );

  function choose(status: TicketStatus) {
    change.reset();
    if (status.requires_note || missingFor(status).length > 0) {
      setAsking(status);
    } else {
      change.mutate({
        from_status_id: ticket.status_id,
        to_status_id: status.id,
      });
    }
  }

  return (
    <Panel title="Status">
      <div>
        <ColourBadge colour={ticket.status_colour}>
          {ticket.status_name}
        </ColourBadge>
      </div>
      {canEdit && type && (
        <div className="flex flex-col gap-2">
          <p className="text-ink-muted text-sm">Change to</p>
          <div className="flex flex-wrap gap-2">
            {nextStatuses(options.statuses, type, ticket.status_id).map(
              (status) => (
                <Button
                  key={status.id}
                  disabled={change.isPending}
                  onClick={() => choose(status)}
                >
                  {status.name}
                </Button>
              ),
            )}
          </div>
        </div>
      )}
      {!asking && <ErrorAlert error={change.error} />}
      {asking && (
        <StatusDialog
          ticket={ticket}
          status={asking}
          missing={missingFor(asking)}
          onClose={() => setAsking(null)}
        />
      )}
    </Panel>
  );
}
