import { unwrap } from "@/lib/api/client";
import { deleteWorkCalendar } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a calendar. */
export function useDeleteWorkCalendar(id: string) {
  return useChange(
    () => unwrap(deleteWorkCalendar({ path: { id } })),
    "delete",
  );
}
