import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LinkEditor } from "@/features/links/link-editor";

export const metadata: Metadata = { title: "Edit link" };

/** Changes one link. */
export default async function EditLinkPage({
  params,
}: PageProps<"/operations/links/[id]/edit">) {
  const { id } = await params;
  return (
    <RequirePermission permission="links.edit">
      <LinkEditor id={id} />
    </RequirePermission>
  );
}
