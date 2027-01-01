import type { StatusGroup } from "@/lib/api/generated";

/** Where a ticket can stand, in words for customers. */
export const CUSTOMER_STATUS_GROUPS: { value: StatusGroup; label: string }[] = [
  { value: "open", label: "Open" },
  { value: "paused", label: "On hold" },
  { value: "resolved", label: "Closed" },
];
