import type { StatusMove } from "@/lib/api/generated";

/** Every change between these statuses, as the start of a choice. */
export function everyMove(statusIds: string[]): StatusMove[] {
  return statusIds.flatMap((from) =>
    statusIds.filter((to) => to !== from).map((to) => ({ from, to })),
  );
}

/** Replaces the statuses that can follow `from`. */
export function withTargets(
  moves: StatusMove[],
  from: string,
  targets: string[],
): StatusMove[] {
  return [
    ...moves.filter((move) => move.from !== from),
    ...targets.map((to) => ({ from, to })),
  ];
}
