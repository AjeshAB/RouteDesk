import type { ComponentProps } from "react";

import { Badge } from "@/components/ui/badge";
import type { IspRefundStatus } from "@/lib/api/generated";

/** What each status is called, in the order of the filter. */
export const REFUND_STATUSES: Record<
  IspRefundStatus,
  { label: string; tone: ComponentProps<typeof Badge>["tone"] }
> = {
  requested: { label: "Requested", tone: "warn" },
  received: { label: "Received", tone: "good" },
  refused: { label: "Refused", tone: "bad" },
};

/** Where a refund stands. */
export function RefundStatusBadge({ status }: { status: IspRefundStatus }) {
  const { label, tone } = REFUND_STATUSES[status];
  return <Badge tone={tone}>{label}</Badge>;
}
