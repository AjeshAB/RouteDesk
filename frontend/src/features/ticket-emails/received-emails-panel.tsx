"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { formatDateTime } from "@/lib/format/date-time";

import { OUTCOMES } from "./outcomes";
import { useReceivedEmails } from "./use-received-emails";

/** The latest emails and what became of them, to find one that seems lost. */
export function ReceivedEmailsPanel() {
  const { data, error } = useReceivedEmails();
  return (
    <Panel title="Latest emails that came in">
      {!data && (error ? <ErrorAlert error={error} /> : <Loading />)}
      {data?.length === 0 && (
        <p className="text-ink-muted">No emails have come in yet.</p>
      )}
      {data && data.length > 0 && (
        <ul className="divide-line flex flex-col divide-y">
          {data.map((email) => (
            <li
              key={email.id}
              className="flex flex-wrap justify-between gap-x-6 gap-y-1 py-2"
            >
              <div className="min-w-0">
                <p className="font-medium break-words">
                  {email.subject || "No subject"}
                </p>
                <p className="text-ink-muted text-sm break-words">
                  {email.address && `${email.address}, `}
                  {formatDateTime(email.received_at)}
                </p>
              </div>
              <p className="text-ink-soft">
                {OUTCOMES[email.outcome]}{" "}
                {email.ticket_id && (
                  <TextLink href={`/operations/tickets/${email.ticket_id}`}>
                    {email.ticket_code}
                  </TextLink>
                )}
              </p>
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}
