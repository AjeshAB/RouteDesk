import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { TicketEditor } from "@/features/tickets/ticket-editor";

export const metadata: Metadata = { title: "Edit ticket" };

/** Changes one ticket. */
export default async function EditTicketPage({
  params,
}: PageProps<"/operations/tickets/[id]/edit">) {
  const { id } = await params;
  return (
    <RequirePermission permission="tickets.edit">
      <TicketEditor id={id} />
    </RequirePermission>
  );
}
