import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listHistory, type EntityType } from "@/lib/api/generated";

/** Who changed a record, newest first. */
export function useHistory(entityType: EntityType, id: string, page: number) {
  return useQuery({
    queryKey: ["history", entityType, id, page],
    queryFn: () =>
      unwrap(
        listHistory({
          query: {
            entity_type: entityType,
            entity_id: id,
            page,
            page_size: 10,
          },
        }),
      ),
    placeholderData: keepPreviousData,
  });
}
