import { unwrap } from "@/lib/api/client";
import { createLink, type NewLink } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a link. */
export function useCreateLink() {
  return useChange((body: NewLink) => unwrap(createLink({ body })));
}
