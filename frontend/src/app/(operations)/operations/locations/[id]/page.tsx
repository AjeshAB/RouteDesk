import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LocationPage } from "@/features/locations/location-page";

export const metadata: Metadata = { title: "Location" };

/** Opens one location. */
export default async function LocationDetailPage({
  params,
}: PageProps<"/operations/locations/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="locations.view">
      <LocationPage id={id} />
    </RequirePermission>
  );
}
