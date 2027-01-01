import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listWorkCalendars } from "@/lib/api/generated";

/** Every calendar with its hours and holidays. */
export function useWorkCalendars() {
  return useQuery({
    queryKey: ["work-calendars"],
    queryFn: () => unwrap(listWorkCalendars()),
  });
}
