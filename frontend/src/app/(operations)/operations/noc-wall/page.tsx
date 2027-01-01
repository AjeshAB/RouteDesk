import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { NocWall } from "@/features/noc-wall/noc-wall";

export const metadata: Metadata = { title: "NOC wall" };

/** Down and weak links of every project, for a screen on the wall. */
export default function NocWallPage() {
  return (
    <RequirePermission permission="noc_wall.view">
      <PageHeader
        title="NOC wall"
        description="Links that are down or weak, across all projects."
      />
      <NocWall />
    </RequirePermission>
  );
}
