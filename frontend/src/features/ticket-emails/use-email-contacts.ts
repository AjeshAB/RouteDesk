import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listEmailContacts } from "@/lib/api/generated";

/** Customer logins and contacts of the project that a ticket is about. */
export function useEmailContacts(ticketId: string) {
  return useQuery({
    queryKey: ["email-contacts", ticketId],
    queryFn: () => unwrap(listEmailContacts({ path: { id: ticketId } })),
  });
}
