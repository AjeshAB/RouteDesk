import type { IspDue } from "@/lib/api/generated";

/** Tells what is due apart. A cost is due once for each period. */
export function dueKey(
  due: Pick<IspDue, "charge_id" | "period_start">,
): string {
  return `${due.charge_id} ${due.period_start}`;
}

/** Where something is due, such as "Kochi, K-0001". */
export function duePlace(
  due: Pick<IspDue, "location_name" | "link_code" | "project_name">,
): string {
  return (
    [due.location_name, due.link_code].filter(Boolean).join(", ") ||
    due.project_name
  );
}

/**
 * Says why these cannot be paid together, or returns null if they can. Costs of a
 * whole location name no ISP, so they fit any.
 */
export function whyNotTogether(
  dues: Pick<IspDue, "isp_id" | "currency">[],
): string | null {
  const isps = new Set(dues.map((due) => due.isp_id).filter(Boolean));
  if (isps.size > 1) {
    return "These belong to several ISPs. Record a payment for each ISP.";
  }
  if (new Set(dues.map((due) => due.currency)).size > 1) {
    return "These have different currencies. Record a payment for each currency.";
  }
  return null;
}
