import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listEmailReports } from "@/lib/api/generated";

/** Every report, and what a new one can be about. */
export function useEmailReports() {
  return useQuery({
    queryKey: ["email-reports"],
    queryFn: () => unwrap(listEmailReports()),
  });
}
