import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { CustomerTicketCreator } from "@/features/customer-tickets/customer-ticket-creator";
import { placeInAddress } from "@/features/tickets/place";

export const metadata: Metadata = { title: "New ticket" };

/** Raises a ticket as a customer. The address can name what it is about. */
export default async function NewCustomerTicketPage({
  searchParams,
}: PageProps<"/customer/tickets/new">) {
  const about = placeInAddress(await searchParams);
  return (
    <RequirePermission permission="tickets.create">
      <CustomerTicketCreator about={about} />
    </RequirePermission>
  );
}
