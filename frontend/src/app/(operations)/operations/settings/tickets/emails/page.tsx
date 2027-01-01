import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { EmailSettings } from "@/features/ticket-emails/email-settings";

export const metadata: Metadata = { title: "Ticket emails" };

/** What customers are emailed, and what their emails become. */
export default function TicketEmailsPage() {
  return (
    <>
      <PageHeader
        title="Emails about tickets"
        description="What is sent, and what arrives."
      />
      <EmailSettings />
    </>
  );
}
