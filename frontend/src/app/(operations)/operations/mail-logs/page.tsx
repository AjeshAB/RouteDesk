import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { MailLogList } from "@/features/mail-logs/mail-log-list";

export const metadata: Metadata = { title: "Mail logs" };

/** Every email that RouteDesk sent or read, for administrators. */
export default function MailLogsPage() {
  return (
    <RequirePermission permission="mail_logs.view">
      <PageHeader
        title="Mail logs"
        description="Every email that was sent or read in the last 90 days. Addresses and subjects are kept, never the text."
      />
      <MailLogList />
    </RequirePermission>
  );
}
