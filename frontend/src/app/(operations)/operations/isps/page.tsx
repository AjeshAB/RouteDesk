import { Plus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { IspList } from "@/features/isps/isp-list";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "ISPs" };

/** Internet providers and who to call there. */
export default async function IspsPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="isps.view">
      <PageHeader
        title="ISPs"
        description="Internet providers and who to call there."
        actions={
          can(user, "isps.create") && (
            <ButtonLink icon={Plus} look="primary" href="/operations/isps/new">
              New ISP
            </ButtonLink>
          )
        }
      />
      <IspList />
    </RequirePermission>
  );
}
