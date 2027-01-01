import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listFiles, type RecordOwner } from "@/lib/api/generated";

/** The files of a project, location, ISP or link, newest first. */
export function useFiles(owner: RecordOwner) {
  return useQuery({
    queryKey: ["files", owner],
    queryFn: () =>
      unwrap(
        listFiles({ query: { owner_kind: owner.kind, owner_id: owner.id } }),
      ),
  });
}
