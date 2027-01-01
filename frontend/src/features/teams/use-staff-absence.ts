import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getStaffAbsence } from "@/lib/api/generated";

/** Whether a colleague is away. */
export function useStaffAbsence(userId: string) {
  return useQuery({
    queryKey: ["staff-absence", userId],
    queryFn: () => unwrap(getStaffAbsence({ path: { id: userId } })),
  });
}
