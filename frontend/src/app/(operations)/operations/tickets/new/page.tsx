import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { placeInAddress } from "@/features/tickets/place";
import { TicketCreator } from "@/features/tickets/ticket-creator";

export const metadata: Metadata = { title: "New ticket" };

/**
 * Raises a ticket. The address can name what it is about, and a subject to
 * start from.
 */
export default async function NewTicketPage({
  searchParams,
}: PageProps<"/operations/tickets/new">) {
  const parameters = await searchParams;
  const about = placeInAddress(parameters);
  const subject =
    typeof parameters.subject === "string" ? parameters.subject : undefined;
  return (
    <RequirePermission permission="tickets.create">
      <TicketCreator about={about} subject={subject} />
    </RequirePermission>
  );
}
