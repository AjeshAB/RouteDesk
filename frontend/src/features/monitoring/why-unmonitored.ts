import type { MonitoringDetails } from "@/lib/api/generated";

/** Explains why a link is not checked, or returns nothing if it is. */
export function whyUnmonitored(
  monitoring: Pick<MonitoringDetails, "is_live" | "settings" | "address">,
): string | null {
  if (!monitoring.is_live) return "Checks start when the link is live.";
  if (!monitoring.settings.is_on)
    return "Monitoring is switched off for this link.";
  if (!monitoring.address)
    return "This link has no static IP address, so there is nothing to ping.";
  return null;
}
