import type { DashboardLink } from "@/lib/api/generated";

/** Names a link by its provider and role: "Jio, Primary". */
export function linkName(
  link: Pick<DashboardLink, "isp_name" | "role_name">,
): string {
  return [link.isp_name, link.role_name].filter(Boolean).join(", ");
}
