import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LocationEditor } from "@/features/locations/location-editor";

export const metadata: Metadata = { title: "Edit location" };

/** Changes one location. */
export default async function EditLocationPage({
  params,
}: PageProps<"/operations/locations/[id]/edit">) {
  const { id } = await params;
  return (
    <RequirePermission permission="locations.edit">
      <LocationEditor id={id} />
    </RequirePermission>
  );
}
