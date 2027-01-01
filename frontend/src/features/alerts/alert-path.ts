import type { Alert } from "@/lib/api/generated";

/** Address of the closest record that an alert is about. */
export function alertPath(
  alert: Pick<Alert, "project_id"> &
    Partial<Pick<Alert, "invoice_id" | "link_id" | "location_id">>,
): string {
  if (alert.invoice_id) return `/operations/invoices/${alert.invoice_id}`;
  if (alert.link_id) return `/operations/links/${alert.link_id}`;
  if (alert.location_id) return `/operations/locations/${alert.location_id}`;
  return `/operations/projects/${alert.project_id}`;
}
