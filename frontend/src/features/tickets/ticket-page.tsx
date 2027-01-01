"use client";

import { Merge } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";
import { StagePanel } from "@/features/links/stage-panel";
import { EmailAddressesPanel } from "@/features/ticket-emails/email-addresses-panel";

import { AssigneesPanel } from "./assignees-panel";
import { MergeDialog } from "./merge-dialog";
import { StatusPanel } from "./status-panel";
import { TagsPanel } from "./tags-panel";
import { TicketFacts } from "./ticket-facts";
import { TimelinePanel } from "./timeline-panel";
import { TimesPanel } from "./times-panel";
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
  const [isMerging, setIsMerging] = useState(false);
  const canDelete = useCan("tickets.delete");
  const canSeeLinks = useCan("links.view");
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
            {ticket.awaits_reply && (
              <span className="self-center">
                <Badge tone="warn">Customer waits for an answer</Badge>
              </span>
            )}
            <MoreMenu
              label="More for this ticket"
              items={
                canEdit && !ticket.merged_into_id
                  ? [
                      {
                        label: "Merge into another ticket",
                        icon: Merge,
                        onSelect: () => setIsMerging(true),
                      },
                    ]
                  : []
              }
              deletion={
                canDelete && {
                  noun: "ticket",
                  name: ticket.code,
                  removal,
                  onDeleted: () => router.push("/operations/tickets"),
                  children:
                    "Its timeline and files are removed too. To keep them, close the ticket instead.",
                }
              }
            />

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
      {ticket.merged_into_id && (
        <Alert tone="warn">
          This ticket was merged into{" "}
          <TextLink href={`/operations/tickets/${ticket.merged_into_id}`}>
            {ticket.merged_into_code}
          </TextLink>
          . Its notes and files are there.
        </Alert>
      )}
      {isMerging && (
        <MergeDialog ticket={ticket} onClose={() => setIsMerging(false)} />
      )}
      <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <div className="flex min-w-0 flex-col gap-4 lg:order-2">
          <StatusPanel
            ticket={ticket}
            options={options.data}
            canEdit={canEdit}
          />
          <TimesPanel ticket={ticket} />
          <AssigneesPanel ticket={ticket} />
          <EmailAddressesPanel ticket={ticket} canEdit={canEdit} />
          <TagsPanel ticket={ticket} canEdit={canEdit} />
        </div>
        <div className="flex min-w-0 flex-col gap-4">
          {ticket.follows_link && ticket.link_id && canSeeLinks && (
            <StagePanel linkId={ticket.link_id} />
          )}
          {ticket.description && (
            <Panel title="Description">
              <p className="break-words whitespace-pre-line">
                {ticket.description}
              </p>
            </Panel>
          )}
          <TicketFacts ticket={ticket} />
          <SectionTabs
            label="Parts of this ticket"
            sections={[
              {
                key: "timeline",
                label: "Timeline",
                content: <TimelinePanel ticket={ticket} canEdit={canEdit} />,
              },
              {
                key: "files",
                label: "Files",
                content: (
                  <FilesPanel
                    owner={{ kind: "ticket", id }}
                    canEdit={canEdit}
                  />
                ),
              },
              {
                key: "details",
                label: "Details",
                content: (
                  <DetailsView
                    record="ticket"
                    details={ticket.details}
                    hiddenKeys={type?.hidden_fields}
                  />
                ),
              },
            ]}
          />
        </div>
      </div>
    </>
  );
}
