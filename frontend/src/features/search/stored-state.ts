import type { StateWord } from "./query-words";

/**
 * A state in the form that the search takes, such as "open" for open tickets.
 * Whether a link works is not stored with it, so the NOC wall answers that,
 * and this gives `null`.
 */
export function storedState(state: StateWord): string | null {
  switch (state.type) {
    case "stage":
      return state.stage;
    case "ticket_group":
      return state.group;
    case "project_status":
    case "location_status":
      return state.status;
    case "monitoring":
      return null;
  }
}
