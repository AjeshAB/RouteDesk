"use client";

import { Upload } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { can } from "@/lib/auth/permissions";

import { IMPORT_PERMISSIONS } from "./import-permissions";

/** Opens the import of a project, for people who may use it. */
export function ImportButton({ projectId }: { projectId: string }) {
  const user = useCurrentUser();
  if (!IMPORT_PERMISSIONS.every((item) => can(user, item))) return null;
  return (
    <ButtonLink icon={Upload} href={`/operations/projects/${projectId}/import`}>
      Import from Excel
    </ButtonLink>
  );
}
