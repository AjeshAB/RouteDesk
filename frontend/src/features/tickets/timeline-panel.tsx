"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import type { Ticket, TicketEntry } from "@/lib/api/generated";

import { EntryDialog } from "./entry-dialog";
import { EntryForm } from "./entry-form";
import { TimelineRow } from "./timeline-row";
import { useTicketTimeline } from "./use-ticket-timeline";

/** Everything that happened to a ticket, newest first, and a form to add to it. */
export function TimelinePanel({
  ticket,
  canEdit,
}: {
  ticket: Ticket;
  canEdit: boolean;
}) {
  const [page, setPage] = useState(1);
  const timeline = useTicketTimeline(ticket.id, page);
  const [correcting, setCorrecting] = useState<TicketEntry | null>(null);
  return (
    // The tab above already says "Timeline".
    <Panel>
      {canEdit && <EntryForm ticket={ticket} />}
      <ErrorAlert error={timeline.error} />
      {timeline.isPending && <Loading />}
      {timeline.data && (
        <>
          <ol className="flex flex-col gap-3">
            {timeline.data.items.map((item) => (
              <TimelineRow
                key={item.key}
                item={item}
                canEdit={canEdit}
                onCorrect={setCorrecting}
              />
            ))}
          </ol>
          <Pagination
            page={timeline.data.page}
            pageSize={timeline.data.page_size}
            total={timeline.data.total}
            onChange={setPage}
          />
        </>
      )}
      {correcting && (
        <EntryDialog
          ticketId={ticket.id}
          entry={correcting}
          onClose={() => setCorrecting(null)}
        />
      )}
    </Panel>
  );
}
