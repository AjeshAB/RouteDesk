import { navigationFor } from "@/components/layout/navigation";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import type { SearchGroup } from "@/lib/api/generated";

import { chipKinds, type KindChip } from "./chip-kinds";
import { filterHits } from "./filter-hits";
import type { StateWord } from "./query-words";
import type { ReadQuery } from "./read-query";
import {
  filteredSection,
  pageSection,
  searchSections,
  watchedSection,
  type SearchSection,
} from "./search-entries";
import { SEARCH_KINDS } from "./search-kinds";
import { stateLabel } from "./state-label";
import { MIN_SEARCH_LENGTH, useSearch } from "./use-search";
import { useTicketStatuses } from "./use-ticket-statuses";
import { useWatchedLinks } from "./use-watched-links";

/** Everything that the search shows for what was typed. */
export interface SearchAnswer {
  sections: SearchSection[];
  chips: KindChip[];
  /** Whether an answer is on its way, and where it is looked for. */
  isBusy: boolean;
  /** Whether what is shown belongs to the text, not to what was typed before. */
  isSettled: boolean;
  error: unknown;
  /** A sentence about the answer, such as how many there are. */
  summary?: string;
  /** What could not be done as asked, or what to type next. */
  note?: string;
  /** What to say when nothing was found. */
  nothing?: string;
}

/**
 * Finds what a read search asks for. Plain words search everything, or one
 * kind. Down and weak links come from the NOC wall, for those who may see it.
 * Other states, such as open tickets or live links, are picked from the best
 * matches of their kind, since the search itself does not know them.
 */
export function useSearchAnswer(read: ReadQuery, typed: string): SearchAnswer {
  const user = useCurrentUser();
  const menu = navigationFor(user);
  const canWatch = useCan("noc_wall.view") && user.portal === "operations";
  const { text, kind, state } = read;
  const hasText = text.length >= MIN_SEARCH_LENGTH;
  const watchStatus = state?.type === "monitoring" ? state.status : null;
  const isWatch = watchStatus !== null && canWatch;

  const everything = useSearch(text, null, !kind && !isWatch);
  const oneKind = useSearch(text, kind, kind !== null && !isWatch);
  const watched = useWatchedLinks(text, watchStatus, isWatch);
  const tickets = useTicketStatuses(!isWatch && state?.type === "ticket_group");

  // Counts for the chips come from the search of everything, also while one
  // kind is shown, as long as it was for the same words.
  const counted =
    hasText && !everything.isPlaceholderData ? everything.data : undefined;
  const chips = chipKinds(user.portal, menu, counted, kind);
  const kindName = kind ? SEARCH_KINDS[kind].label.toLowerCase() : "";
  const forText = hasText ? ` for “${text}”` : "";

  if (isWatch && state) {
    const wall = watched.data;
    const status = stateLabel(state).toLowerCase();
    const count = wall?.links.length ?? 0;
    const notes = [
      wall?.is_stopped
        ? "Checks have stopped, so this may be out of date."
        : "",
      wall?.is_cut
        ? "More links are affected than fit here. Add a word to narrow them down."
        : "",
    ];
    return {
      sections: wall ? watchedSection(user.portal, wall) : [],
      chips,
      isBusy: watched.isFetching && (!wall || watched.isPlaceholderData),
      isSettled: !watched.isPlaceholderData,
      error: watched.error,
      summary:
        count > 0 ? `Links that are ${status}${forText}: ${count}.` : undefined,
      note: notes.filter(Boolean).join(" ") || undefined,
      nothing: `No links are ${status}${forText} right now.`,
    };
  }

  if (!hasText) {
    // "tickets" alone still finds the page with the tickets.
    const pages =
      typed.length >= MIN_SEARCH_LENGTH ? [pageSection(menu, typed)] : [];
    return {
      sections: pages.filter((section) => section.entries.length > 0),
      chips,
      isBusy: false,
      isSettled: true,
      error: null,
      note: read.isPhrase
        ? `Add a name, code or place to search ${kindName || "for"}, such as a customer or a city.`
        : "Type at least 2 characters. Use several words to narrow it down, such as an ISP and a city.",
    };
  }

  const query = kind ? oneKind : everything;
  const data = query.data ?? [];
  const isBusy = query.isFetching && (!query.data || query.isPlaceholderData);
  const base = {
    chips,
    isBusy,
    isSettled: !query.isPlaceholderData,
    error: query.error,
    nothing: `Nothing found for “${text}”. Check the spelling or try fewer words.`,
  };
  const group = kind ? data.find((item) => item.kind === kind) : undefined;
  const cutNote =
    group && group.total > group.hits.length
      ? `The best ${group.hits.length} of ${group.total}. Add a word to narrow them down.`
      : undefined;

  if (state?.type === "ticket_group" && tickets.isLoading) {
    // Showing every ticket first would make the list jump.
    return { ...base, isBusy: true, sections: [] };
  }

  if (state && kind && state.type !== "monitoring") {
    const hits = group ? filterHits(group.hits, state, tickets.statuses) : [];
    if (hits !== null) {
      const phrase = statePhrase(state, kindName);
      return {
        ...base,
        sections: filteredSection(user.portal, kind, hits),
        summary:
          hits.length > 0
            ? `${capitalised(phrase)}${forText}: ${hits.length}.`
            : undefined,
        note:
          group && group.total > group.hits.length
            ? `Picked from the best ${group.hits.length} of ${group.total} ${kindName}. Add a word to narrow them down.`
            : undefined,
        nothing: `No ${phrase}${forText}.`,
      };
    }
  }

  const unread =
    state?.type === "monitoring"
      ? "Only people who can see the NOC wall can find links by whether they work, so these are all matching links."
      : state?.type === "ticket_group"
        ? "The ticket statuses could not be loaded, so these are all matching tickets."
        : undefined;
  return {
    ...base,
    sections: searchSections(user.portal, menu, text, data, kind),
    summary: kind ? undefined : summaryOf(data),
    note: unread ?? cutNote,
  };
}

/** How many matches there are, and of how many kinds. */
function summaryOf(groups: SearchGroup[]): string | undefined {
  if (groups.length < 2) return undefined;
  const total = groups.reduce((sum, group) => sum + group.total, 0);
  return `${total} matches in ${groups.length} kinds. The best come first.`;
}

/** The records that a state asks for, such as "open tickets". */
function statePhrase(state: StateWord, kindName: string): string {
  const label = stateLabel(state);
  switch (state.type) {
    case "stage":
      return `${kindName} at the stage “${label}”`;
    case "ticket_group":
      return `${label.toLowerCase()} ${kindName}`;
    default:
      return `${kindName} marked “${label}”`;
  }
}

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}
