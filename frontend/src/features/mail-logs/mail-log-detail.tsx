"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PropertyList } from "@/components/ui/property-list";
import { SidePanel } from "@/components/ui/side-panel";
import { TicketLink } from "@/features/tickets/ticket-link";
import { formatDateTime } from "@/lib/format/date-time";

import {
  MAIL_KINDS,
  describeDetail,
  describeRecipient,
  describeSender,
} from "./mail-log-labels";
import { MailStatusBadge } from "./mail-status-badge";
import { useMailLog } from "./use-mail-logs";

interface MailLogDetailProps {
  id: string;
  onClose: () => void;
}

/**
 * Everything the log knows of one email. The text itself is never kept, because
 * some emails hold secret links.
 */
export function MailLogDetail({ id, onClose }: MailLogDetailProps) {
  const { data: log, error } = useMailLog(id);
  return (
    <SidePanel title={log?.subject || "Email"} onClose={onClose}>
      {!log && (error ? <ErrorAlert error={error} /> : <Loading />)}
      {log && (
        <div className="flex flex-col gap-4">
          <PropertyList
            properties={[
              {
                label: "Status",
                value: <MailStatusBadge status={log.status} />,
              },
              {
                label: "Direction",
                value: log.direction === "sent" ? "Sent" : "Received",
              },
              { label: "Kind", value: MAIL_KINDS[log.kind] },
              { label: "About", value: describeDetail(log) },
              { label: "From", value: describeSender(log) },
              { label: "To", value: describeRecipient(log) },
              { label: "Subject", value: log.subject || "No subject" },
              {
                label: "Ticket",
                value: log.ticket_id && (
                  <TicketLink id={log.ticket_id}>
                    {log.ticket_code ?? "Open ticket"}
                  </TicketLink>
                ),
              },
              { label: "Customer", value: log.project_name },
              {
                label: log.direction === "sent" ? "Written" : "Read",
                value: formatDateTime(log.created_at),
              },
              {
                label: "Sent",
                value: log.sent_at && formatDateTime(log.sent_at),
              },
              {
                label: "Tries",
                value: log.direction === "sent" ? String(log.tries) : null,
              },
              { label: "Last change", value: formatDateTime(log.updated_at) },
            ]}
          />
          {log.problem && (
            <div className="bg-well rounded-control px-4 py-3">
              <p className="text-ink-muted text-sm">
                {log.status === "cancelled"
                  ? "Why it was not sent"
                  : "What the mail server said"}
              </p>
              <p className="font-medium break-words">{log.problem}</p>
            </div>
          )}
        </div>
      )}
    </SidePanel>
  );
}
