"use client";

import { Pencil } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FactList } from "@/components/ui/fact-list";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { useCan } from "@/features/auth/current-user-provider";
import { HistoryPanel } from "@/features/history/history-panel";

import { SHARING } from "./sharing-options";
import { TeamDialog } from "./team-dialog";
import { TeamMembersPanel } from "./team-members-panel";
import { useTeam } from "./use-team";

/** Page body for a team, its people and its history. */
export function TeamPage({ id }: { id: string }) {
  const { data: team, error } = useTeam(id);
  const canEdit = useCan("teams.edit");
  const [isEditing, setIsEditing] = useState(false);

  if (!team) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <PageHeader
        title={team.name}
        description={team.description}
        actions={
          canEdit && (
            <Button icon={Pencil} onClick={() => setIsEditing(true)}>
              Edit
            </Button>
          )
        }
      />
      <SectionTabs
        label="Parts of this team"
        sections={[
          {
            key: "people",
            label: "People",
            content: <TeamMembersPanel team={team} />,
          },
          {
            key: "about",
            label: "How it works",
            content: (
              <Panel
                title="How the team works"
                description="People have the role of their position while they are in the team, next to their own roles."
              >
                <FactList
                  facts={[
                    {
                      label: "Leads get",
                      value: team.lead_role_name ?? "No role",
                    },
                    {
                      label: "Employees get",
                      value: team.employee_role_name ?? "No role",
                    },
                    {
                      label: "New tickets are shared out",
                      value: SHARING[team.sharing ?? "by_hand"].label,
                    },
                    {
                      label: "Status",
                      value: team.is_active ? "In use" : "Switched off",
                    },
                  ]}
                />
              </Panel>
            ),
          },
          {
            key: "history",
            label: "History",
            content: <HistoryPanel entityType="team" id={id} />,
          },
        ]}
      />
      {isEditing && (
        <TeamDialog team={team} onClose={() => setIsEditing(false)} />
      )}
    </>
  );
}
