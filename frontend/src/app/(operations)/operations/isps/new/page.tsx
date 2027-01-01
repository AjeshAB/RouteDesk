import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { IspCreator } from "@/features/isps/isp-creator";

export const metadata: Metadata = { title: "New ISP" };

/** Adds an ISP. */
export default function NewIspPage() {
  return (
    <RequirePermission permission="isps.create">
      <IspCreator />
    </RequirePermission>
  );
}
