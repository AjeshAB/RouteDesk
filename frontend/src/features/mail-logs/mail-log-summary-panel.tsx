"use client";

import { ArrowRight } from "lucide-react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { formatDateTime } from "@/lib/format/date-time";

import { MailDirectionIcon } from "./mail-direction-icon";
import { MailStatusBadge } from "./mail-status-badge";
import { useMailLogSummary } from "./use-mail-logs";

const LOG_PAGE = "/operations/mail-logs";

/** A few counts and the latest emails, for people who look after mail. */
export function MailLogSummaryPanel() {
  const canView = useCan("mail_logs.view");
  const { data, error } = useMailLogSummary(canView);
  if (!canView) return null;
  const figures = data && [
    { label: "Sent today", value: data.sent_today },
    { label: "Received today", value: data.received_today },
    { label: "Waiting", value: data.queued },
    { label: "Failed this week", value: data.failed },
  ];
  return (
    <Panel
      title="Mail"
      actions={
        <TextLink href={LOG_PAGE}>
          <span className="inline-flex items-center gap-1">
            Open the mail log <ArrowRight size={16} aria-hidden />
          </span>
        </TextLink>
      }
    >
      {!data && (error ? <ErrorAlert error={error} /> : <Loading />)}
      {figures && (
        <dl className="flex flex-wrap gap-x-6 gap-y-1">
          {figures.map(({ label, value }) => (
            <div key={label} className="flex items-baseline gap-2">
              <dt className="text-ink-muted text-sm">{label}</dt>
              <dd
                className={
                  label === "Failed this week" && value > 0
                    ? "text-bad font-semibold"
                    : "font-semibold"
                }
              >
                {value}
              </dd>
            </div>
          ))}
        </dl>
      )}
      {data && data.failed > 0 && (
        <TextLink href={`${LOG_PAGE}?status=failed`}>
          See the emails that failed
        </TextLink>
      )}
      {data?.latest.length === 0 && (
        <p className="text-ink-muted">No emails have been sent or read yet.</p>
      )}
      {data && data.latest.length > 0 && (
        <ul className="divide-line flex flex-col divide-y">
          {data.latest.map((log) => (
            <li
              key={log.id}
              className="flex items-center justify-between gap-3 py-2"
            >
              <span className="flex min-w-0 items-center gap-2">
                <MailDirectionIcon direction={log.direction} />
                <span className="min-w-0">
                  <span className="block truncate font-medium">
                    {log.subject || "No subject"}
                  </span>
                  <span className="text-ink-muted block truncate text-sm">
                    {log.direction === "sent"
                      ? (log.to_address ?? "")
                      : (log.from_address ?? "Unknown sender")}
                    , {formatDateTime(log.created_at)}
                  </span>
                </span>
              </span>
              <MailStatusBadge status={log.status} />
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}
