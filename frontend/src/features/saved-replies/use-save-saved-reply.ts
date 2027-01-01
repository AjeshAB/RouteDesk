import { unwrap } from "@/lib/api/client";
import {
  createSavedReply,
  updateSavedReply,
  type SavedReplyInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a saved reply, or changes the one with this id. */
export function useSaveSavedReply(id?: string) {
  return useChange((body: SavedReplyInput) =>
    unwrap(
      id
        ? updateSavedReply({ path: { id }, body })
        : createSavedReply({ body }),
    ),
  );
}
