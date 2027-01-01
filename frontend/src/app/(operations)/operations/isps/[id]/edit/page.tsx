import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { IspEditor } from "@/features/isps/isp-editor";

export const metadata: Metadata = { title: "Edit ISP" };

/** Changes one ISP. */
export default async function EditIspPage({
  params,
}: PageProps<"/operations/isps/[id]/edit">) {
  const { id } = await params;
  return (
    <RequirePermission permission="isps.edit">
      <IspEditor id={id} />
    </RequirePermission>
  );
}
