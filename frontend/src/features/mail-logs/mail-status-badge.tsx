import { Badge } from "@/components/ui/badge";
import type { MailLogStatus } from "@/lib/api/generated";

import { MAIL_STATUSES } from "./mail-log-labels";

/** Where an email stands, as a coloured word. */
export function MailStatusBadge({ status }: { status: MailLogStatus }) {
  const { label, tone } = MAIL_STATUSES[status];
  return <Badge tone={tone}>{label}</Badge>;
}
