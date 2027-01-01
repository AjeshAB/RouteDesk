import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { LocationList } from "@/features/locations/location-list";

export const metadata: Metadata = { title: "Locations" };

/** The customer's own locations. The API leaves out everyone else's. */
export default function CustomerLocationsPage() {
  return (
    <RequirePermission permission="locations.view">
      <PageHeader
        title="Locations"
        description="Your sites and their internet links."
      />
      <LocationList />
    </RequirePermission>
  );
}
