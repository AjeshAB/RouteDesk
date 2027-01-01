import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { ListSettings } from "@/features/lists/list-settings";
import { SellersPanel } from "@/features/sellers/sellers-panel";
import { TaxPanel } from "@/features/tax-categories/tax-panel";

export const metadata: Metadata = { title: "Settings" };

/** Your company, tax rates and the lists that forms offer. */
export default function SettingsPage() {
  return (
    <RequirePermission permission="settings.view">
      <PageHeader
        title="Settings"
        description="Your company, tax rates, and the choices that forms offer."
        actions={
          <>
            <ButtonLink href="/operations/settings/fields">
              Form fields
            </ButtonLink>
            <ButtonLink href="/operations/settings/alerts">
              Alert rules
            </ButtonLink>
          </>
        }
      />
      <div className="grid items-start gap-4 xl:grid-cols-2">
        <SellersPanel />
        <TaxPanel />
      </div>
      <ListSettings />
    </RequirePermission>
  );
}
