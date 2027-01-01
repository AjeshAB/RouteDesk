"use client";

import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";

import { AssigneesPanel } from "./assignees-panel";
import { StatusPanel } from "./status-panel";
import { TicketFacts } from "./ticket-facts";
import { TimelinePanel } from "./timeline-panel";
import { useDeleteTicket } from "./use-delete-ticket";
import { useTicket } from "./use-ticket";
import { useTicketOptions } from "./use-ticket-options";

/** Page body for a ticket: its story on the left, where it stands on the right. */
export function TicketPage({ id }: { id: string }) {
  const router = useRouter();
  const { data: ticket, error } = useTicket(id);
  const options = useTicketOptions();
  const removal = useDeleteTicket(id);
  const canEdit = useCan("tickets.edit");
  const canDelete = useCan("tickets.delete");
  const problem = error ?? options.error;

  if (!ticket || !options.data) {
    return problem ? <ErrorAlert error={problem} /> : <Loading />;
  }
  const type = options.data.types.find((item) => item.id === ticket.type_id);
  return (
    <>
      <PageHeader
        title={ticket.subject}
        description={ticket.code}
        actions={
          <>
            {canDelete && (
              <DeleteButton
                noun="ticket"
                name={ticket.code}
                removal={removal}
                onDeleted={() => router.push("/operations/tickets")}
              >
                Its timeline and files are removed too. To keep them, close the
                ticket instead.
              </DeleteButton>
            )}
            {canEdit && (
              <ButtonLink
                look="primary"
                href={`/operations/tickets/${id}/edit`}
              >
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <div className="flex min-w-0 flex-col gap-4 lg:order-2">
          <StatusPanel
            ticket={ticket}
            options={options.data}
            canEdit={canEdit}
          />
          <AssigneesPanel ticket={ticket} />
          <TicketFacts ticket={ticket} />
        </div>
        <div className="flex min-w-0 flex-col gap-4">
          {ticket.description && (
            <Panel title="Description">
              <p className="break-words whitespace-pre-line">
                {ticket.description}
              </p>
            </Panel>
          )}
          <TimelinePanel ticketId={id} canEdit={canEdit} />
          <FilesPanel owner={{ kind: "ticket", id }} canEdit={canEdit} />
          <DetailsView
            record="ticket"
            details={ticket.details}
            hiddenKeys={type?.hidden_fields}
          />
        </div>
      </div>
    </>
  );
}
