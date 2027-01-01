import { unwrap } from "@/lib/api/client";
import { setStaffAbsence, type StaffAbsence } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Says that a colleague is away, or back. */
export function useSetStaffAbsence(userId: string) {
  return useChange((body: StaffAbsence) =>
    unwrap(setStaffAbsence({ path: { id: userId }, body })),
  );
}
