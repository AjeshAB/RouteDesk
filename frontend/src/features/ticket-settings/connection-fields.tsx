"use client";

import { SelectField } from "@/components/ui/select-field";
import { STAGES, STAGES_TO_LIVE } from "@/features/links/link-stage";
import { useTeams } from "@/features/teams/use-teams";
import type {
  Stage,
  TicketSettingsInput,
  TicketType,
} from "@/lib/api/generated";

/** Steps during which somebody has to do something. */
const WORKING_STAGES = STAGES_TO_LIVE.filter((stage) => stage !== "live");

interface ConnectionFieldsProps {
  types: TicketType[];
  value: Pick<TicketSettingsInput, "connection_type_id" | "stage_teams">;
  /** Messages by field. */
  errors?: Record<string, string>;
  onTypeChange: (id: string | null) => void;
  onTeamsChange: (teams: TicketSettingsInput["stage_teams"]) => void;
}

/** Which tickets follow a new link, and which team has them at each step. */
export function ConnectionFields({
  types,
  value,
  errors = {},
  onTypeChange,
  onTeamsChange,
}: ConnectionFieldsProps) {
  const teams = useTeams().data ?? [];
  const stageTeams = value.stage_teams ?? [];

  function setTeam(stage: Stage, teamId: string) {
    const others = stageTeams.filter((item) => item.stage !== stage);
    onTeamsChange(teamId ? [...others, { stage, team_id: teamId }] : others);
  }

  return (
    <div className="grid gap-4 md:grid-cols-3">
      <SelectField
        label="Type of the ticket for a new link"
        hint="Tickets of this type follow their link."
        emptyLabel="New links get no ticket"
        error={errors.connection_type_id}
        options={types
          .filter(
            (type) => type.is_active || type.id === value.connection_type_id,
          )
          .map((type) => ({ value: type.id, label: type.name }))}
        value={value.connection_type_id}
        onChange={(id) => onTypeChange(id || null)}
      />
      {value.connection_type_id &&
        WORKING_STAGES.map((stage) => (
          <SelectField
            key={stage}
            label={`Team at “${STAGES[stage].label}”`}
            emptyLabel="Stays with the team before"
            error={errors.stage_teams}
            options={teams
              .filter((team) => team.is_active)
              .map((team) => ({ value: team.id, label: team.name }))}
            value={stageTeams.find((item) => item.stage === stage)?.team_id}
            onChange={(id) => setTeam(stage, id)}
          />
        ))}
    </div>
  );
}
