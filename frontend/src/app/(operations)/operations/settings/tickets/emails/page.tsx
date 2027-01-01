import type { Metadata } from "next";

import { EmailSettings } from "@/features/ticket-emails/email-settings";

export const metadata: Metadata = { title: "Ticket emails" };

/** What customers are emailed, and what their emails become. */
export default function TicketEmailsPage() {
  return <EmailSettings />;
}
