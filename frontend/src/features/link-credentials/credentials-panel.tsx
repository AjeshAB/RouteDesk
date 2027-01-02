"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { Credential } from "@/lib/api/generated";

import { CredentialCard } from "./credential-card";
import { CredentialDialog } from "./credential-dialog";
import { useCredentials } from "./use-credentials";

/** Wi-Fi, router and other logins of a link. For staff only. */
export function CredentialsPanel({
  linkId,
  canEdit,
}: {
  linkId: string;
  canEdit: boolean;
}) {
  const credentials = useCredentials(linkId);
  const [editing, setEditing] = useState<Credential | "new" | null>(null);
  return (
    <Panel
      title="Logins and passwords"
      description="A password hides itself after 30 seconds. Every look is recorded in the history."
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add login
          </Button>
        )
      }
    >
      <ErrorAlert error={credentials.error} />
      {credentials.isPending && <Loading />}
      {credentials.data?.length === 0 && (
        <p className="text-ink-muted">No logins yet.</p>
      )}
      {credentials.data && credentials.data.length > 0 && (
        <ul className="flex flex-col gap-4">
          {credentials.data.map((credential) => (
            <CredentialCard
              key={credential.id}
              credential={credential}
              canEdit={canEdit}
              onEdit={() => setEditing(credential)}
            />
          ))}
        </ul>
      )}
      {editing && (
        <CredentialDialog
          linkId={linkId}
          credential={editing === "new" ? undefined : editing}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
