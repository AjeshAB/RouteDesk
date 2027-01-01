import type { RecordKind } from "@/lib/api/generated";

/** What each kind of record is called, in the order people set them up. */
export const RECORD_NAMES: Record<RecordKind, string> = {
  project: "Projects",
  billing_profile: "Billing profiles",
  location: "Locations",
  link: "ISP links",
  equipment: "Equipment",
  isp: "ISPs",
  ticket: "Tickets",
};
