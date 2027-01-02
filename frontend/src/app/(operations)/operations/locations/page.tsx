import { Plus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { LocationList } from "@/features/locations/location-list";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Locations" };

/** Every site, across all projects. */
export default async function LocationsPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="locations.view">
      <PageHeader
        title="Locations"
        description="Every site, across all projects."
        actions={
          can(user, "locations.create") && (
            <ButtonLink
              icon={Plus}
              look="primary"
              href="/operations/locations/new"
            >
              New location
            </ButtonLink>
          )
        }
      />
      <LocationList />
    </RequirePermission>
  );
}
