import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listProjects, type ListProjectsData } from "@/lib/api/generated";

/** Search text, filters and page of the project list. */
export type ProjectQuery = NonNullable<ListProjectsData["query"]>;

/** One page of projects. */
export function useProjects(query: ProjectQuery, isEnabled = true) {
  return useQuery({
    queryKey: ["projects", "list", query],
    queryFn: () => unwrap(listProjects({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
    enabled: isEnabled,
  });
}
