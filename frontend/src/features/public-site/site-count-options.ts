import type { SelectOption } from "@/components/ui/select-option";
import type { SiteCount } from "@/lib/api/generated";

/** The sizes that the contact form offers, in the words of the ticket. */
export const SITE_COUNT_OPTIONS: (SelectOption & { value: SiteCount })[] = [
  { value: "up_to_10", label: "1 to 10" },
  { value: "up_to_50", label: "11 to 50" },
  { value: "up_to_200", label: "51 to 200" },
  { value: "more_than_200", label: "More than 200" },
];
