import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listSellers } from "@/lib/api/generated";

/** Our own companies, the default one first. */
export function useSellers() {
  return useQuery({
    queryKey: ["sellers"],
    queryFn: () => unwrap(listSellers()),
  });
}
