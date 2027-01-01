import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listSavedReplies } from "@/lib/api/generated";

/** Every saved reply, by name. */
export function useSavedReplies() {
  return useQuery({
    queryKey: ["saved-replies"],
    queryFn: () => unwrap(listSavedReplies()),
  });
}
