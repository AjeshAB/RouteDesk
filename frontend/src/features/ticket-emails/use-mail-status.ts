import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getMailStatus } from "@/lib/api/generated";

/** Whether emails go out and come in, as of a few seconds ago. */
export function useMailStatus() {
  return useQuery({
    queryKey: ["mail-status"],
    queryFn: () => unwrap(getMailStatus()),
    refetchInterval: 10_000,
  });
}
