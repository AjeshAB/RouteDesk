"use client";

import { Badge } from "@/components/ui/badge";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import type { Team } from "@/lib/api/generated";

import { useTeams } from "./use-teams";

const COLUMNS: Column<Team>[] = [
  {
    header: "Team",
    render: (team) => (
      <>
        <TextLink href={`/operations/teams/${team.id}`}>{team.name}</TextLink>
        <span className="text-ink-muted block text-sm">{team.description}</span>
      </>
    ),
  },
  { header: "People", render: (team) => team.member_count },
  {
    header: "Leads get",
    render: (team) => team.lead_role_name ?? "No role",
  },
  {
    header: "Employees get",
    render: (team) => team.employee_role_name ?? "No role",
  },
  {
    header: "Status",
    render: (team) =>
      team.is_active ? (
        <Badge tone="good">In use</Badge>
      ) : (
        <Badge>Switched off</Badge>
      ),
  },
];

/** All teams. */
export function TeamList() {
  const teams = useTeams();
  return (
    <Panel>
      {teams.isPending && <Loading />}
      <ErrorAlert error={teams.error} />
      {teams.data && (
        <DataTable
          caption="Teams"
          columns={COLUMNS}
          rows={teams.data}
          rowKey={(team) => team.id}
          emptyMessage="There are no teams yet."
        />
      )}
    </Panel>
  );
}
