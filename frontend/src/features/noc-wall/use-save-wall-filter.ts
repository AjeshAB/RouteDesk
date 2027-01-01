import { unwrap } from "@/lib/api/client";
import {
  createWallFilter,
  updateWallFilter,
  type WallFilterInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Saves a new filter of the wall, or changes the one with this id. */
export function useSaveWallFilter(id?: string) {
  return useChange((body: WallFilterInput) =>
    unwrap(
      id
        ? updateWallFilter({ path: { id }, body })
        : createWallFilter({ body }),
    ),
  );
}
