import { unwrap } from "@/lib/api/client";
import { updateLink, type LinkInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes the details of a link. */
export function useUpdateLink(id: string) {
  return useChange((body: LinkInput) =>
    unwrap(updateLink({ path: { id }, body })),
  );
}
