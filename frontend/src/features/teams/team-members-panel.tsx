"use client";

import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { Select } from "@/components/ui/select";
import { useCan } from "@/features/auth/current-user-provider";
import type { Team, TeamMember, TeamPosition } from "@/lib/api/generated";

import { AbsenceButton } from "./absence-button";
import { AddMemberDialog } from "./add-member-dialog";
import { describeAbsence } from "./describe-absence";
import { POSITION_LABELS, POSITION_OPTIONS } from "./positions";
import { useRemoveTeamMember } from "./use-remove-team-member";
import { useSetTeamMember } from "./use-set-team-member";
import { useTeamMembers } from "./use-team-members";

/** Who is in a team and as what, with what can be changed about it. */
export function TeamMembersPanel({ team }: { team: Team }) {
  const members = useTeamMembers(team.id);
  const setMember = useSetTeamMember(team.id);
  const remove = useRemoveTeamMember(team.id);
  const canManage = useCan("teams.manage_members");
  const canFindUsers = useCan("users.view");
  const [isAdding, setIsAdding] = useState(false);
  const [toRemove, setToRemove] = useState<TeamMember | null>(null);

  const columns: Column<TeamMember>[] = [
    {
      header: "Person",
      render: (member) => (
        <>
          <span className="font-semibold">{member.full_name}</span>
          <span className="text-ink-muted block text-sm">{member.email}</span>
        </>
      ),
    },
    {
      header: "Position",
      render: (member) =>
        canManage ? (
          <Select
            aria-label={`Position of ${member.full_name}`}
            className="max-w-40"
            disabled={setMember.isPending}
            value={member.position}
            onChange={(event) =>
              setMember.mutate({
                userId: member.user_id,
                position: event.target.value as TeamPosition,
              })
            }
          >
            {POSITION_OPTIONS.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </Select>
        ) : (
          <Badge tone={member.position === "lead" ? "brand" : "neutral"}>
            {POSITION_LABELS[member.position]}
          </Badge>
        ),
    },
    {
      header: "Status",
      render: (member) =>
        !member.is_active ? (
          <Badge tone="bad">Deactivated</Badge>
        ) : member.absence.is_away ? (
          <Badge tone="warn">{describeAbsence(member.absence)}</Badge>
        ) : (
          <Badge tone="good">Active</Badge>
        ),
    },
  ];
  if (canManage) {
    columns.push({
      header: "Actions",
      render: (member) => (
        <div className="flex flex-wrap gap-1">
          <AbsenceButton
            person={{ id: member.user_id, name: member.full_name }}
            absence={member.absence}
          />
          <Button
            look="quiet"
            aria-label={`Remove ${member.full_name}`}
            onClick={() => {
              remove.reset();
              setToRemove(member);
            }}
          >
            Remove
          </Button>
        </div>
      ),
    });
  }

  return (
    <Panel title="People">
      {members.isPending && <Loading />}
      <ErrorAlert error={members.error ?? setMember.error} />
      {members.data && (
        <DataTable
          caption={`People in ${team.name}`}
          columns={columns}
          rows={members.data}
          rowKey={(member) => member.user_id}
          emptyMessage="Nobody is in this team yet."
        />
      )}
      {canManage && canFindUsers && team.is_active && members.data && (
        <div>
          <Button onClick={() => setIsAdding(true)}>Add person</Button>
        </div>
      )}
      {isAdding && members.data && (
        <AddMemberDialog
          team={team}
          memberIds={members.data.map((member) => member.user_id)}
          onClose={() => setIsAdding(false)}
        />
      )}
      {toRemove && (
        <ConfirmDialog
          title={`Remove ${toRemove.full_name} from ${team.name}?`}
          confirmLabel="Remove from team"
          isBusy={remove.isPending}
          error={remove.error}
          onClose={() => setToRemove(null)}
          onConfirm={() =>
            remove.mutate(toRemove.user_id, {
              onSuccess: () => setToRemove(null),
            })
          }
        >
          <p>
            They lose the access that came with this team. Their own roles and
            other teams stay.
          </p>
        </ConfirmDialog>
      )}
    </Panel>
  );
}
