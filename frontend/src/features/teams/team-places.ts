import type { TeamPlace, TeamPosition } from "@/lib/api/generated";

/** Puts a person in a team, changes their position, or takes them out with "". */
export function withPlace(
  places: TeamPlace[],
  teamId: string,
  position: TeamPosition | "",
): TeamPlace[] {
  const others = places.filter((place) => place.team_id !== teamId);
  return position === "" ? others : [...others, { team_id: teamId, position }];
}
