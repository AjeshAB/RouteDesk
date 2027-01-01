import type { DashboardLink } from "@/lib/api/generated";

/** Writes the ordered speed: "100 Mbps", or "100 / 20 Mbps" if upload differs. */
export function formatSpeed({
  download_mbps: down,
  upload_mbps: up,
}: Pick<DashboardLink, "download_mbps" | "upload_mbps">): string {
  if (!down) return "–";
  return up && up !== down ? `${down} / ${up} Mbps` : `${down} Mbps`;
}
