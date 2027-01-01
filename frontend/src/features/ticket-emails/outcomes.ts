import type { IncomingOutcome } from "@/lib/api/generated";

/** What became of an email, in words. */
export const OUTCOMES: Record<IncomingOutcome, string> = {
  ticket: "New ticket",
  reply: "Reply in",
  note: "Internal note in",
  automatic: "Left alone, because a program sent it",
  unknown_sender: "Left alone, because the sender is not known",
  not_allowed: "Left alone, because the sender may not raise tickets",
  unreadable: "Could not be read. It is still in the mailbox",
};
