import type { SelectOption } from "@/components/ui/select-option";
import type { TicketColour } from "@/lib/api/generated";

const NAMES: Record<TicketColour, string> = {
  grey: "Grey",
  blue: "Blue",
  purple: "Purple",
  teal: "Teal",
  green: "Green",
  amber: "Amber",
  red: "Red",
  pink: "Pink",
};

/** The colours as entries of a drop-down list. */
export const COLOUR_OPTIONS: SelectOption[] = Object.entries(NAMES).map(
  ([value, label]) => ({ value, label }),
);
