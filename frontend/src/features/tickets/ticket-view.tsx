"use client";

import { useRouter } from "next/navigation";
import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { SideCard } from "@/components/ui/side-card";
import { SideSection } from "@/components/ui/side-section";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";
import { StagePanel } from "@/features/links/stage-panel";
import { EmailAddressesPanel } from "@/features/ticket-emails/email-addresses-panel";

import { Followers } from "./followers";
import { MergeDialog } from "./merge-dialog";
import { StatusMenu } from "./status-menu";
import { TagsPanel } from "./tags-panel";
import { TicketHeader } from "./ticket-header";
import { TicketLink } from "./ticket-link";
import { closeTicketPeek, TICKET_TAB_PARAM } from "./ticket-peek-address";
import { TicketProperties } from "./ticket-properties";
import { TimelinePanel } from "./timeline-panel";
import { TimesPanel } from "./times-panel";
import { useTicket } from "./use-ticket";
import { useTicketOptions } from "./use-ticket-options";

interface TicketViewProps {
  id: string;
  /**
   * `page` for the ticket's own page, `panel` when it lies over a list. The
   * layout follows the room it gets, not the width of the screen.
   */
  place: "page" | "panel";
}

/**
 * A ticket: its story on the left, and in one box on the right where it
 * stands, who works on it and what it is about, as in Jira.
 */
export function TicketView({ id, place }: TicketViewProps) {
  const router = useRouter();
  const { data: ticket, error } = useTicket(id);
  const options = useTicketOptions();
  const canEdit = useCan("tickets.edit");
  const canSeeLinks = useCan("links.view");
  const [isMerging, setIsMerging] = useState(false);
  const isPanel = place === "panel";
  const problem = error ?? options.error;

  if (!ticket || !options.data) {
    return problem ? <ErrorAlert error={problem} /> : <Loading />;
  }
  const type = options.data.types.find((item) => item.id === ticket.type_id);
  return (
    // The columns follow the room the ticket gets, on its page or in a panel.
    <div className="@container">
      <div className="flex min-w-0 flex-col gap-4">
        <TicketHeader
          ticket={ticket}
          place={place}
          onMerge={() => setIsMerging(true)}
          onDeleted={() =>
            isPanel ? closeTicketPeek() : router.push("/operations/tickets")
          }
        />
        {ticket.merged_into_id && (
          <Alert tone="warn">
            This ticket was merged into{" "}
            {isPanel ? (
              <TicketLink id={ticket.merged_into_id}>
                {ticket.merged_into_code}
              </TicketLink>
            ) : (
              <TextLink href={`/operations/tickets/${ticket.merged_into_id}`}>
                {ticket.merged_into_code}
              </TextLink>
            )}
            . Its notes and files are there.
          </Alert>
        )}
        {isMerging && (
          <MergeDialog ticket={ticket} onClose={() => setIsMerging(false)} />
        )}
        <div className="grid items-start gap-4 @3xl:grid-cols-[minmax(0,1fr)_19rem] @5xl:grid-cols-[minmax(0,1fr)_21rem]">
          <div className="min-w-0 @3xl:order-2">
            <SideCard label="About this ticket">
              <SideSection title="Status">
                <StatusMenu
                  ticket={ticket}
                  options={options.data}
                  canEdit={canEdit}
                />
              </SideSection>
              <TicketProperties ticket={ticket} />
              <TimesPanel ticket={ticket} />
              <TagsPanel ticket={ticket} canEdit={canEdit} />
              <EmailAddressesPanel ticket={ticket} canEdit={canEdit} />
              <Followers ticket={ticket} />
            </SideCard>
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
            <SectionTabs
              label="Parts of this ticket"
              // Over a list, the list keeps its own tab in the address.
              param={isPanel ? TICKET_TAB_PARAM : undefined}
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
      </div>
    </div>
  );
}
