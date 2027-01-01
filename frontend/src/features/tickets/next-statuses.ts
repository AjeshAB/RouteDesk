import type { TicketStatus, TicketType } from "@/lib/api/generated";

/**
 * The statuses that a ticket can change to, in order.
 *
 * Mirrors the rule of the backend, which has the last word.
 */
export function nextStatuses(
  statuses: TicketStatus[],
  type: Pick<TicketType, "status_ids" | "moves">,
  current: string,
): TicketStatus[] {
  const used = type.status_ids ?? [];
  const moves = type.moves ?? [];
  const isUsed = (id: string) => used.length === 0 || used.includes(id);
  // A ticket can have a status that its type does not use, if its type was
  // changed. It may then go anywhere.
  const isFree = moves.length === 0 || !isUsed(current);
  return statuses.filter(
    (status) =>
      status.is_active &&
      status.id !== current &&
      isUsed(status.id) &&
      (isFree ||
        moves.some((move) => move.from === current && move.to === status.id)),
  );
}
