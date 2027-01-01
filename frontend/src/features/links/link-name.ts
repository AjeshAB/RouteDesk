import type { Link } from "@/lib/api/generated";

/** What a link is called at its location, such as "Jio, Primary". */
export function linkName(link: Pick<Link, "isp_name" | "role_name">): string {
  return [link.isp_name, link.role_name].filter(Boolean).join(", ");
}
