import { Badge } from "@/components/ui/badge";
import type { UserTeam } from "@/lib/api/generated";

/** The teams of a person, with those they lead marked. */
export function TeamBadges({ teams }: { teams: UserTeam[] }) {
  return (
    <span className="flex flex-wrap gap-1.5">
      {teams.map((team) => (
        <Badge
          key={team.id}
          tone={team.position === "lead" ? "brand" : "neutral"}
        >
          {team.name}
          {team.position === "lead" && " (Lead)"}
        </Badge>
      ))}
    </span>
  );
}
