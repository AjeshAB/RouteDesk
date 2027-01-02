import type { SelectOption } from "@/components/ui/select-option";
import { EMAIL_EVENTS } from "@/features/ticket-emails/email-events";
import { OUTCOMES } from "@/features/ticket-emails/outcomes";
import type {
  IncomingOutcome,
  MailDirection,
  MailKind,
  MailLog,
  MailLogStatus,
  TicketEmailEvent,
} from "@/lib/api/generated";

/** What an email was for, in words. */
export const MAIL_KINDS: Record<MailKind, string> = {
  ticket: "Ticket",
  alert: "Alert",
  report: "Email report",
  password_reset: "Password reset",
  test_email: "Test email",
  report_test: "Report sent to try it",
};

/** Where an email stands, in words, with the colour of its badge. */
export const MAIL_STATUSES: Record<
  MailLogStatus,
  { label: string; tone: "info" | "good" | "bad" | "neutral" | "warn" }
> = {
  queued: { label: "Waiting", tone: "warn" },
  sent: { label: "Sent", tone: "good" },
  failed: { label: "Failed", tone: "bad" },
  cancelled: { label: "Cancelled", tone: "neutral" },
  received: { label: "Received", tone: "info" },
};

/** The tabs above the list. An empty value shows both directions. */
export const DIRECTION_TABS: { value: "" | MailDirection; label: string }[] = [
  { value: "", label: "All" },
  { value: "sent", label: "Sent" },
  { value: "received", label: "Received" },
];

/** Entries of a drop-down list, from a record of labels. */
function optionsOf<Key extends string>(
  labels: Record<Key, string | { label: string }>,
): SelectOption[] {
  return Object.entries<string | { label: string }>(labels).map(
    ([value, label]) => ({
      value,
      label: typeof label === "string" ? label : label.label,
    }),
  );
}

export const KIND_OPTIONS = optionsOf(MAIL_KINDS);
export const STATUS_OPTIONS = optionsOf(MAIL_STATUSES);

/**
 * More about what an email was for, such as "You or a rule reply" for a ticket
 * email, or what became of one that came in. Empty when there is nothing to add.
 */
export function describeDetail(log: MailLog): string | null {
  const detail = log.detail;
  if (!detail) return null;
  if (log.kind !== "ticket") return detail.replaceAll("_", " ");
  if (log.direction === "received") {
    return OUTCOMES[detail as IncomingOutcome] ?? detail;
  }
  return EMAIL_EVENTS[detail as TicketEmailEvent]?.label ?? detail;
}

/** Who sent an email, or why nobody did. */
export function describeSender(log: MailLog): string {
  if (log.from_address) return log.from_address;
  if (log.direction === "received") return "Unknown sender";
  if (log.status === "sent") {
    return "No mail server is set up, so it only went to the server's log";
  }
  return "Not sent yet";
}

/** Who an email went to. One that came in went to the helpdesk mailbox. */
export function describeRecipient(log: MailLog): string {
  return log.to_address ?? "Helpdesk mailbox";
}
