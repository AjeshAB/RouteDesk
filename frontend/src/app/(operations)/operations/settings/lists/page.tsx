import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { ListSettings } from "@/features/lists/list-settings";

export const metadata: Metadata = { title: "Choice lists" };

/** The choices that forms offer. */
export default function ListSettingsPage() {
  return (
    <RequirePermission permission="settings.view">
      <PageHeader
        title="Choice lists"
        description="What people can choose from in forms."
      />
      <ListSettings />
    </RequirePermission>
  );
}
