"use client";

import { Alert } from "@/components/ui/alert";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";

import { ConversationPanel } from "./conversation-panel";
import { CustomerTicketFacts } from "./customer-ticket-facts";
import { CustomerTicketStatus } from "./customer-ticket-status";
import { useCustomerTicket } from "./use-customer-ticket";

/** Page body for a ticket as its customer sees it. */
export function CustomerTicketPage({ id }: { id: string }) {
  const { data: ticket, error } = useCustomerTicket(id);
  const mayWrite = useCan("tickets.create");
  if (!ticket) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <PageHeader
        title={ticket.subject}
        description={ticket.code}
        actions={
          <span className="self-center">
            <CustomerTicketStatus ticket={ticket} />
          </span>
        }
      />
      {ticket.merged_into_id && (
        <Alert tone="warn">
          This ticket goes on as{" "}
          <TextLink href={`/customer/tickets/${ticket.merged_into_id}`}>
            {ticket.merged_into_code}
          </TextLink>
          . Your messages and files are there.
        </Alert>
      )}
      <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <div className="flex min-w-0 flex-col gap-4">
          {ticket.description && (
            <Panel title="Description">
              <p className="break-words whitespace-pre-line">
                {ticket.description}
              </p>
            </Panel>
          )}
          <ConversationPanel ticket={ticket} />
          <FilesPanel
            owner={{ kind: "ticket", id }}
            canEdit={false}
            canAdd={mayWrite && !ticket.merged_into_id}
          />
          <DetailsView record="ticket" details={ticket.details} />
        </div>
        <CustomerTicketFacts ticket={ticket} />
      </div>
    </>
  );
}
