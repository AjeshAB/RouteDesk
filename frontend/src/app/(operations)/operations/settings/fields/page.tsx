import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { FieldSettings } from "@/features/fields/field-settings";

export const metadata: Metadata = { title: "Form fields" };

/** Which fields forms ask for, and fields of your own. */
export default function FieldSettingsPage() {
  return (
    <RequirePermission permission="settings.view">
      <PageHeader
        title="Form fields"
        description="Hide the fields you do not use, require the ones you need, and add your own."
        actions={
          <ButtonLink href="/operations/settings">Back to settings</ButtonLink>
        }
      />
      <FieldSettings />
    </RequirePermission>
  );
}
