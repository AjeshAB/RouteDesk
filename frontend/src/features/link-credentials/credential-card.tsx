"use client";

import { Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { FactList } from "@/components/ui/fact-list";
import type { Credential } from "@/lib/api/generated";

import { CREDENTIAL_KINDS } from "./credential-kinds";
import { PasswordCell } from "./password-cell";
import { useDeleteCredential } from "./use-delete-credential";

/** One login of a link. */
export function CredentialCard({
  credential,
  canEdit,
  onEdit,
}: {
  credential: Credential;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteCredential(credential.id);
  const kind = CREDENTIAL_KINDS[credential.kind];
  return (
    <li className="border-line flex flex-col gap-3 border-t pt-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 className="flex items-center gap-2 font-semibold">
          {credential.name}
          {credential.name !== kind.label && <Badge>{kind.label}</Badge>}
        </h3>
        {canEdit && (
          <div className="flex gap-2">
            <Button
              icon={Pencil}
              onClick={onEdit}
              aria-label={`Edit login ${credential.name}`}
            >
              Edit
            </Button>
            <DeleteButton noun="login" name={credential.name} removal={removal}>
              The stored password is removed and cannot be brought back.
            </DeleteButton>
          </div>
        )}
      </div>
      <FactList
        facts={[
          { label: kind.usernameLabel, value: credential.username },
          {
            label: "Password",
            value: <PasswordCell credential={credential} />,
          },
          { label: "Address", value: credential.address },
          { label: "Notes", value: credential.notes },
        ]}
      />
    </li>
  );
}
