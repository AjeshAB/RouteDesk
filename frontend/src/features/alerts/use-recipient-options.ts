import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listRecipientOptions } from "@/lib/api/generated";

/** The staff and staff roles that a rule can name. */
export function useRecipientOptions() {
  return useQuery({
    queryKey: ["alert-recipients"],
    queryFn: () => unwrap(listRecipientOptions()),
  });
}
