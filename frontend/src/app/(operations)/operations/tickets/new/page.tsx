import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { placeInAddress } from "@/features/tickets/place";
import { TicketCreator } from "@/features/tickets/ticket-creator";

export const metadata: Metadata = { title: "New ticket" };

/** Raises a ticket. The address can name what it is about. */
export default async function NewTicketPage({
  searchParams,
}: PageProps<"/operations/tickets/new">) {
  const about = placeInAddress(await searchParams);
  return (
    <RequirePermission permission="tickets.create">
      <TicketCreator about={about} />
    </RequirePermission>
  );
}
