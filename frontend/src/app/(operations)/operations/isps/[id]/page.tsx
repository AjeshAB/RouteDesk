import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { IspPage } from "@/features/isps/isp-page";

export const metadata: Metadata = { title: "ISP" };

/** Opens one ISP. */
export default async function IspDetailPage({
  params,
}: PageProps<"/operations/isps/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="isps.view">
      <IspPage id={id} />
    </RequirePermission>
  );
}
