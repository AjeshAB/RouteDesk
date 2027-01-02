"use client";

import { ChevronDown } from "lucide-react";
import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Menu } from "@/components/ui/menu";
import { Spinner } from "@/components/ui/spinner";
import { useRecordFields } from "@/features/fields/use-record-fields";
import type { Ticket, TicketOptions, TicketStatus } from "@/lib/api/generated";
import { classNames } from "@/lib/class-names";

import { ColourBadge, colourLook } from "./colour-badge";
import { missingDetails } from "./missing-details";
import { nextStatuses } from "./next-statuses";
import { StatusDialog } from "./status-dialog";
import { useChangeTicketStatus } from "./use-change-ticket-status";

interface StatusMenuProps {
  ticket: Ticket;
  options: TicketOptions;
  canEdit: boolean;
}

/**
 * The status of a ticket as a button in its colour, which opens the statuses
 * that can follow. One click less than a row of buttons, and far smaller.
 */
export function StatusMenu({ ticket, options, canEdit }: StatusMenuProps) {
  const change = useChangeTicketStatus(ticket.id);
  const [asking, setAsking] = useState<TicketStatus | null>(null);
  const type = options.types.find((item) => item.id === ticket.type_id);
  const fields = useRecordFields("ticket").flatMap((group) => group.fields);
  const missingFor = (status: TicketStatus) =>
    missingDetails(ticket, type, status, fields);
  const next =
    canEdit && type
      ? nextStatuses(options.statuses, type, ticket.status_id)
      : [];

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
    <div className="flex flex-col gap-2">
      {next.length === 0 ? (
        <div>
          <ColourBadge colour={ticket.status_colour}>
            {ticket.status_name}
          </ColourBadge>
        </div>
      ) : (
        <Menu
          label={`Status: ${ticket.status_name}. Change it`}
          header={
            <p className="text-ink-muted px-3 pt-1 pb-1.5 text-sm">Change to</p>
          }
          items={next.map((status) => ({
            label: status.name,
            onSelect: () => choose(status),
          }))}
          isDisabled={change.isPending}
          className={classNames(
            "inline-flex min-h-10 items-center gap-2 self-start rounded-[10px] px-3 font-semibold transition-[opacity,transform] duration-150 hover:opacity-85 active:not-disabled:scale-[0.97] disabled:opacity-60",
            colourLook(ticket.status_colour),
          )}
        >
          {ticket.status_name}
          {change.isPending ? (
            <Spinner />
          ) : (
            <ChevronDown size={16} aria-hidden />
          )}
        </Menu>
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
    </div>
  );
}
