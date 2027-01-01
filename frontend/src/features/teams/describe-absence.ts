import type { StaffAbsence } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

/** Says until when somebody is away, for a badge. */
export function describeAbsence({ back_at }: StaffAbsence): string {
  return back_at ? `Away until ${formatDateTime(back_at)}` : "Away";
}
