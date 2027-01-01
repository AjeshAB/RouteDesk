import type { StatusGroup } from "@/lib/api/generated";

/** The groups that give a status its meaning. */
export const STATUS_GROUPS: Record<
  StatusGroup,
  { label: string; hint: string }
> = {
  open: { label: "Open", hint: "Somebody has to work on the ticket." },
  paused: { label: "Paused", hint: "The ticket waits for something." },
  resolved: { label: "Resolved", hint: "The ticket is done." },
};
