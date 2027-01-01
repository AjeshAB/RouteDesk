import type { ComponentProps } from "react";

import { Badge } from "@/components/ui/badge";
import type { IspPaymentStatus } from "@/lib/api/generated";

/** What each status is called, in the order of the filter. */
export const PAYMENT_STATUSES: Record<
  IspPaymentStatus,
  { label: string; tone: ComponentProps<typeof Badge>["tone"] }
> = {
  paid: { label: "Paid", tone: "good" },
  waived: { label: "Nothing to pay", tone: "neutral" },
  rejected: { label: "Rejected", tone: "bad" },
};

/** Whether a payment counts. */
export function PaymentStatusBadge({ status }: { status: IspPaymentStatus }) {
  const { label, tone } = PAYMENT_STATUSES[status];
  return <Badge tone={tone}>{label}</Badge>;
}
