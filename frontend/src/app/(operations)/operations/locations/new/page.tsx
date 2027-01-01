import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LocationCreator } from "@/features/locations/location-creator";

export const metadata: Metadata = { title: "New location" };

/** Adds a location. */
export default async function NewLocationPage({
  searchParams,
}: PageProps<"/operations/locations/new">) {
  const { project } = await searchParams;
  const projectId = typeof project === "string" ? project : undefined;
  return (
    <RequirePermission permission="locations.create">
      <LocationCreator projectId={projectId} />
    </RequirePermission>
  );
}
