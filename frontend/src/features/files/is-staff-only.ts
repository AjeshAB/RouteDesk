import type { RecordOwnerKind } from "@/lib/api/generated";

/**
 * Whether files of these records are never shown to customers, whatever is
 * chosen. They are about what we pay.
 */
export function isStaffOnly(kind: RecordOwnerKind): boolean {
  return kind === "isp_payment" || kind === "expense";
}
