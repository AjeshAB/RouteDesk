import { unwrap } from "@/lib/api/client";
import {
  createListOption,
  updateListOption,
  type ListKey,
  type ListOptionInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a choice to a list, or changes the one with this id. */
export function useSaveListOption(list: ListKey, id?: string) {
  return useChange((option: ListOptionInput) =>
    unwrap(
      id
        ? updateListOption({ path: { id }, body: option })
        : createListOption({ body: { list, option } }),
    ),
  );
}
