import type { ComponentProps } from "react";

import { Badge } from "@/components/ui/badge";
import type { Invoice, InvoiceStatus } from "@/lib/api/generated";

/** What each status is called, in the order of the filter. */
export const STATUSES: Record<
  InvoiceStatus,
  { label: string; tone: ComponentProps<typeof Badge>["tone"] }
> = {
  draft: { label: "Draft", tone: "neutral" },
  unpaid: { label: "Not paid", tone: "brand" },
  part_paid: { label: "Partly paid", tone: "warn" },
  overdue: { label: "Overdue", tone: "bad" },
  paid: { label: "Paid", tone: "good" },
  credited: { label: "Taken back", tone: "neutral" },
};

/** Where an invoice stands. A credit note only says what it is. */
export function InvoiceStatusBadge({
  invoice,
}: {
  invoice: Pick<Invoice, "kind" | "status">;
}) {
  if (invoice.kind === "credit_note") return <Badge>Credit note</Badge>;
  const { label, tone } = STATUSES[invoice.status];
  return <Badge tone={tone}>{label}</Badge>;
}
