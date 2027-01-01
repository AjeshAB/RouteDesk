import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listBillingProfiles } from "@/lib/api/generated";

/** The billing profiles of a project. */
export function useBillingProfiles(projectId: string) {
  return useQuery({
    queryKey: ["billing-profiles", projectId],
    queryFn: () => unwrap(listBillingProfiles({ path: { id: projectId } })),
  });
}
