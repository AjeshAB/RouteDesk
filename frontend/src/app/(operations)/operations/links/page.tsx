import { Plus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { LinkList } from "@/features/links/link-list";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "ISP links" };

/** Every internet link, across all locations. */
export default async function LinksPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="links.view">
      <PageHeader
        title="ISP links"
        description="Every internet link, across all locations."
        actions={
          can(user, "links.create") && (
            <ButtonLink icon={Plus} look="primary" href="/operations/links/new">
              New link
            </ButtonLink>
          )
        }
      />
      <LinkList />
    </RequirePermission>
  );
}
