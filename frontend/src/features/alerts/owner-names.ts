import type { AlertOwnerKind } from "@/lib/api/generated";

/** What the place of a rule or pause is called inside a sentence. */
export const OWNER_NAMES: Record<AlertOwnerKind, string> = {
  company: "the company",
  project: "the project",
  location: "the location",
  link: "this link",
};
