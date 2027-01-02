import type { MonitoredLink } from "@/lib/api/generated";

/** Opening words of a subject, for a link with a problem. */
const PROBLEMS: Partial<Record<MonitoredLink["status"], string>> = {
  down: "Link down",
  weak: "Link weak",
};

/**
 * The address of a new ticket about a link, with a subject that says what is
 * wrong, in the words that monitoring uses for the tickets it raises itself.
 */
export function raiseTicketAddress(
  link: Pick<
    MonitoredLink,
    "link_id" | "status" | "isp_name" | "location_name"
  >,
): string {
  const query = new URLSearchParams({ link: link.link_id });
  const problem = PROBLEMS[link.status];
  if (problem) {
    query.set(
      "subject",
      `${problem}: ${link.isp_name} at ${link.location_name}`,
    );
  }
  return `/operations/tickets/new?${query}`;
}
