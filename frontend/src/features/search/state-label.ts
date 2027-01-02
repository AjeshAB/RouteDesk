import { STAGES } from "@/features/links/link-stage";
import { LOCATION_STATUSES } from "@/features/locations/location-status";
import { STATUSES } from "@/features/monitoring/statuses";
import { PROJECT_STATUSES } from "@/features/projects/project-status";
import { STATUS_GROUPS } from "@/features/ticket-settings/status-groups";

import type { StateWord } from "./query-words";

/** What a state is called, with the names that its pages use. */
export function stateLabel(state: StateWord): string {
  switch (state.type) {
    case "monitoring":
      return STATUSES[state.status].label;
    case "stage":
      return STAGES[state.stage].label;
    case "ticket_group":
      return STATUS_GROUPS[state.group].label;
    case "project_status":
      return (
        PROJECT_STATUSES.find((item) => item.value === state.status)?.label ??
        state.status
      );
    case "location_status":
      return (
        LOCATION_STATUSES.find((item) => item.value === state.status)?.label ??
        state.status
      );
  }
}
