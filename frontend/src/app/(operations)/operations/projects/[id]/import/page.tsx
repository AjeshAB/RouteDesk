import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { IMPORT_PERMISSIONS } from "@/features/site-imports/import-permissions";
import { SiteImportPage } from "@/features/site-imports/site-import-page";

export const metadata: Metadata = { title: "Import locations" };

/** Imports locations and links into one project. */
export default async function ImportPage({
  params,
}: PageProps<"/operations/projects/[id]/import">) {
  const { id } = await params;
  return (
    <RequirePermission permission={IMPORT_PERMISSIONS}>
      <SiteImportPage projectId={id} />
    </RequirePermission>
  );
}
