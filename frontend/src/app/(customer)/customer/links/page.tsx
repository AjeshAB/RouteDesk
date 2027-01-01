import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { LinkList } from "@/features/links/link-list";

export const metadata: Metadata = { title: "Links" };

/** The customer's own links. The API leaves out everyone else's. */
export default function CustomerLinksPage() {
  return (
    <RequirePermission permission="links.view">
      <PageHeader
        title="Links"
        description="Every internet link at your sites."
      />
      <LinkList />
    </RequirePermission>
  );
}
