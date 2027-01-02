import type { SearchHit, TicketStatus } from "@/lib/api/generated";

import type { StateWord } from "./query-words";

/**
 * Keeps the matches that stand where the search asked, by the status that
 * each match carries. Ticket statuses are named by each company, so their
 * groups come from `statuses`. Returns `null` when that cannot be told, so the
 * caller can say so instead of hiding everything.
 */
export function filterHits(
  hits: SearchHit[],
  state: StateWord,
  statuses: TicketStatus[] | undefined,
): SearchHit[] | null {
  switch (state.type) {
    case "stage":
      return hits.filter((hit) => hit.status === state.stage);
    case "project_status":
    case "location_status":
      return hits.filter((hit) => hit.status === state.status);
    case "ticket_group": {
      if (!statuses) return null;
      const names = new Set(
        statuses
          .filter((status) => status.group === state.group)
          .flatMap((status) => [status.name, status.customer_name ?? ""]),
      );
      return hits.filter((hit) => hit.status && names.has(hit.status));
    }
    case "monitoring":
      // Whether a link answers is not in the search. See `useWatchedLinks`.
      return null;
  }
}
