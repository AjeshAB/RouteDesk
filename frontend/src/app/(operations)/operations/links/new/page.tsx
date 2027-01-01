import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LinkCreator } from "@/features/links/link-creator";

export const metadata: Metadata = { title: "New link" };

/** Adds a link. */
export default async function NewLinkPage({
  searchParams,
}: PageProps<"/operations/links/new">) {
  const { location } = await searchParams;
  const locationId = typeof location === "string" ? location : undefined;
  return (
    <RequirePermission permission="links.create">
      <LinkCreator locationId={locationId} />
    </RequirePermission>
  );
}
