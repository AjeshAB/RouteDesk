import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listReceivedEmails } from "@/lib/api/generated";

/** The latest emails that came in, newest first. */
export function useReceivedEmails() {
  return useQuery({
    queryKey: ["received-emails"],
    queryFn: () => unwrap(listReceivedEmails()),
    refetchInterval: 10_000,
  });
}
