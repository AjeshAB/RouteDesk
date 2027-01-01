import { unwrap } from "@/lib/api/client";
import {
  createWorkCalendar,
  updateWorkCalendar,
  type WorkCalendarInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a calendar, or changes the one with this id. */
export function useSaveWorkCalendar(id?: string) {
  return useChange((body: WorkCalendarInput) =>
    unwrap(
      id
        ? updateWorkCalendar({ path: { id }, body })
        : createWorkCalendar({ body }),
    ),
  );
}
