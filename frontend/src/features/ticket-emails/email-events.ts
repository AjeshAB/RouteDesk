import type { TicketEmailEvent } from "@/lib/api/generated";

const PLACEHOLDERS =
  "You can use {ticket}, {subject}, {status}, {project}, {location}, {link} and {circuit}";

/** When each kind of email is sent, and what its text can use. */
export const EMAIL_EVENTS: Record<
  TicketEmailEvent,
  { label: string; hint: string }
> = {
  received: {
    label: "A new ticket of theirs has arrived",
    hint: `${PLACEHOLDERS}. A line is left out if the ticket has nothing for it.`,
  },
  added: {
    label: "You add them to a ticket",
    hint: `${PLACEHOLDERS}.`,
  },
  replied: {
    label: "You or a rule reply",
    hint: `{message} is the reply. ${PLACEHOLDERS}.`,
  },
  closed: {
    label: "Their ticket is done",
    hint: `${PLACEHOLDERS}. Not sent for a ticket that was merged.`,
  },
};
