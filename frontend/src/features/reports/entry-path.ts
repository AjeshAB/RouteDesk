import type { ReportEntry } from "@/lib/api/generated";

/**
 * Address of the record behind an entry, or null for what is still due, which has
 * no record yet.
 */
export function entryPath(
  entry: Pick<ReportEntry, "kind" | "record_id">,
): string | null {
  if (!entry.record_id) return null;
  switch (entry.kind) {
    case "invoice":
    case "credit_note":
      return `/operations/invoices/${entry.record_id}`;
    case "isp_payment":
    case "isp_refund":
      return `/operations/isp-payments/${entry.record_id}`;
    case "location_expense":
    case "office_expense":
      return `/operations/expenses/${entry.record_id}`;
    case "isp_due":
      return null;
  }
}
