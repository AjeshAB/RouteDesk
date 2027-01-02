"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { BillingProfile } from "@/lib/api/generated";

import { BillingProfileCard } from "./billing-profile-card";
import { BillingProfileDialog } from "./billing-profile-dialog";
import { useBillingProfiles } from "./use-billing-profiles";

/** Who the invoices of a project are addressed to. */
export function BillingProfilesPanel({
  projectId,
  canEdit,
}: {
  projectId: string;
  canEdit: boolean;
}) {
  const profiles = useBillingProfiles(projectId);
  const [editing, setEditing] = useState<BillingProfile | "new" | null>(null);
  return (
    <Panel
      title="Billing profiles"
      description="Who invoices are addressed to. Add more than one if locations are billed separately."
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add billing profile
          </Button>
        )
      }
    >
      <ErrorAlert error={profiles.error} />
      {profiles.isPending && <Loading />}
      {profiles.data?.length === 0 && (
        <p className="text-ink-muted">No billing profiles yet.</p>
      )}
      {profiles.data && profiles.data.length > 0 && (
        <ul className="flex flex-col gap-3">
          {profiles.data.map((profile) => (
            <BillingProfileCard
              key={profile.id}
              profile={profile}
              canEdit={canEdit}
              onEdit={() => setEditing(profile)}
            />
          ))}
        </ul>
      )}
      {editing && (
        <BillingProfileDialog
          projectId={projectId}
          profile={editing === "new" ? undefined : editing}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
