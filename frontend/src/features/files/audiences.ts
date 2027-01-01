import type { FileAudience } from "@/lib/api/generated";

/** Who can see a file, from the smallest group to the largest. */
export const AUDIENCES: {
  value: FileAudience;
  label: string;
  /** Short form for lists. */
  badge: string;
}[] = [
  {
    value: "costs",
    label: "Only staff who see ISP costs",
    badge: "Costs only",
  },
  { value: "staff", label: "All staff", badge: "Staff" },
  {
    value: "customer",
    label: "Staff and the customer",
    badge: "Customer sees it",
  },
];
