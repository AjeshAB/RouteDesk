import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listCountries } from "@/lib/api/generated";

/** Countries with their states. */
export function useCountries() {
  return useQuery({
    queryKey: ["countries"],
    queryFn: () => unwrap(listCountries()),
    staleTime: Infinity,
  });
}
