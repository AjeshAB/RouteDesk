import type { SelectOption } from "@/components/ui/select-option";
import type { TeamPosition } from "@/lib/api/generated";

/** What a position is called on screen. */
export const POSITION_LABELS: Record<TeamPosition, string> = {
  lead: "Lead",
  employee: "Employee",
};

/** The positions as entries of a drop-down list. */
export const POSITION_OPTIONS: (SelectOption & { value: TeamPosition })[] = [
  { value: "employee", label: POSITION_LABELS.employee },
  { value: "lead", label: POSITION_LABELS.lead },
];
