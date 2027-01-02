"use client";

import { TicketPlus } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { CustomerTicket } from "@/lib/api/generated";

import { canReply } from "./can-reply";
import { ConversationMessage } from "./conversation-message";
import { ReplyForm } from "./reply-form";
import { useCustomerReplies } from "./use-customer-replies";

/** What the customer and support wrote, oldest first, and a box to answer. */
export function ConversationPanel({ ticket }: { ticket: CustomerTicket }) {
  const replies = useCustomerReplies(ticket.id);
  const mayWrite = useCan("tickets.create");
  const isTooLate = !ticket.merged_into_id && !canReply(ticket);
  return (
    <Panel title="Messages">
      <ErrorAlert error={replies.error} />
      {replies.isPending && <Loading />}
      {replies.data?.length === 0 && (
        <p className="text-ink-muted">No messages yet.</p>
      )}
      {replies.data && replies.data.length > 0 && (
        <ol className="flex flex-col gap-3">
          {replies.data.map((reply) => (
            <ConversationMessage
              key={reply.id}
              author={
                reply.is_from_staff
                  ? "Support"
                  : (reply.author_name ?? "A removed account")
              }
              isFromStaff={reply.is_from_staff}
              at={reply.created_at}
              editedAt={reply.edited_at}
            >
              {reply.body}
            </ConversationMessage>
          ))}
        </ol>
      )}
      {mayWrite && canReply(ticket) && <ReplyForm ticket={ticket} />}
      {mayWrite && isTooLate && (
        <div className="flex flex-wrap items-center justify-between gap-3">
          <p className="text-ink-soft">
            This ticket was closed a while ago. Raise a new one if something is
            still wrong.
          </p>
          <ButtonLink
            icon={TicketPlus}
            href={
              ticket.link_id
                ? `/customer/tickets/new?link=${ticket.link_id}`
                : "/customer/tickets/new"
            }
          >
            Raise ticket
          </ButtonLink>
        </div>
      )}
    </Panel>
  );
}
