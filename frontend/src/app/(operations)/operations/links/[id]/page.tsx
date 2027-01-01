import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LinkPage } from "@/features/links/link-page";

export const metadata: Metadata = { title: "Link" };

/** Opens one link. */
export default async function LinkDetailPage({
  params,
}: PageProps<"/operations/links/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="links.view">
      <LinkPage id={id} />
    </RequirePermission>
  );
}
