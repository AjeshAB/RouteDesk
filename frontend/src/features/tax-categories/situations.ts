import type { Situation } from "@/lib/api/generated";

/** What each tax situation means, in the order they are shown. */
export const SITUATIONS: Record<Situation, string> = {
  same_region: "Same state as our company",
  same_territory: "Same union territory as our company",
  other_region: "Another state",
  zero_rated: "Special economic zone or abroad",
};
