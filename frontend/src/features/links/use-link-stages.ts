import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listLinkStages } from "@/lib/api/generated";

/** The steps a link took, and those the signed-in person can take. */
export function useLinkStages(linkId: string) {
  return useQuery({
    queryKey: ["links", linkId, "stages"],
    queryFn: () => unwrap(listLinkStages({ path: { id: linkId } })),
  });
}
