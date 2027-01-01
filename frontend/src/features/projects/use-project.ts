import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getProject } from "@/lib/api/generated";

/** One project. */
export function useProject(id: string) {
  return useQuery({
    queryKey: ["projects", id],
    queryFn: () => unwrap(getProject({ path: { id } })),
  });
}
