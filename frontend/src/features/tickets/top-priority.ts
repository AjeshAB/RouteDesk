import type { TicketPriority } from "@/lib/api/generated";

/**
 * The most urgent priority that tickets can get: the active one that comes
 * first. A boost gives a ticket this one, and the backend picks it the same way.
 */
export function topPriority(
  priorities: TicketPriority[],
): TicketPriority | undefined {
  return priorities
    .filter((priority) => priority.is_active)
    .reduce<TicketPriority | undefined>(
      (best, priority) =>
        !best || priority.position < best.position ? priority : best,
      undefined,
    );
}
