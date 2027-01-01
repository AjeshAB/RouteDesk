import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { ListSettings } from "@/features/lists/list-settings";

export const metadata: Metadata = { title: "Settings" };

/** Lists that an administrator can extend. */
export default function SettingsPage() {
  return (
    <RequirePermission permission="settings.view">
      <PageHeader
        title="Settings"
        description="The choices that forms offer. Changes show up everywhere at once."
      />
      <ListSettings />
    </RequirePermission>
  );
}
