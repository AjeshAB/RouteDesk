import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { searchEverything, type SearchKind } from "@/lib/api/generated";

/** Shorter text would match nearly everything, so the API refuses it. */
export const MIN_SEARCH_LENGTH = 2;

/**
 * Matches of every kind, or more of them for a single `kind`. With `isWanted`
 * false nothing is asked, but earlier answers for the same text still show.
 */
export function useSearch(
  text: string,
  kind: SearchKind | null,
  isWanted = true,
) {
  const query = { text, kind: kind ?? undefined };
  return useQuery({
    queryKey: ["search", query],
    queryFn: () => unwrap(searchEverything({ query })),
    // Keeps the old matches on screen while the next ones load.
    placeholderData: keepPreviousData,
    enabled: isWanted && text.length >= MIN_SEARCH_LENGTH,
  });
}
