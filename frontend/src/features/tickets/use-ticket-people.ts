import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketPeople } from "@/lib/api/generated";

/** Everyone who can work on tickets. */
export function useTicketPeople() {
  return useQuery({
    queryKey: ["ticket-people"],
    queryFn: () => unwrap(listTicketPeople()),
  });
}
