import type { Portal, SearchPage, SearchTarget } from "@/lib/api/generated";

const FOLDERS: Record<SearchPage, string> = {
  project: "projects",
  location: "locations",
  link: "links",
  isp: "isps",
  ticket: "tickets",
  invoice: "invoices",
  isp_payment: "isp-payments",
  expense: "expenses",
  user: "users",
  team: "teams",
  role: "roles",
};

/** Address of the list of records of one kind, in the portal of the person. */
export function listPath(portal: Portal, page: SearchPage): string {
  return `/${portal}/${FOLDERS[page]}`;
}

/** Address of the page that a match opens, in the portal of the person. */
export function targetPath(portal: Portal, target: SearchTarget): string {
  return `/${portal}/${FOLDERS[target.page]}/${target.id}`;
}
