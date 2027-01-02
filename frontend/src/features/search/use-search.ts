import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { searchEverything, type SearchKind } from "@/lib/api/generated";

/** Shorter text would match nearly everything, so the API refuses it. */
export const MIN_SEARCH_LENGTH = 2;

/**
 * Matches of every kind, or more of them for a single `kind`. With a `state`
 * as well, such as "open" for tickets, only records that stand there are
 * found, and the text can be empty. With `isWanted` false nothing is asked,
 * but earlier answers for the same text still show.
 */
export function useSearch(
  text: string,
  kind: SearchKind | null,
  state: string | null,
  isWanted = true,
) {
  const hasState = kind !== null && state !== null;
  const query = {
    // A single letter next to a state is left out, as it would be refused.
    text: text.length >= MIN_SEARCH_LENGTH ? text : undefined,
    kind: kind ?? undefined,
    state: hasState ? state : undefined,
  };
  return useQuery({
    queryKey: ["search", query],
    queryFn: () => unwrap(searchEverything({ query })),
    // Keeps the old matches on screen while the next ones load.
    placeholderData: keepPreviousData,
    enabled: isWanted && (hasState || text.length >= MIN_SEARCH_LENGTH),
  });
}
