"use client";

import { replaceAddressQuery, useAddressQuery } from "./use-address-query";

/**
 * The filters of a list, and the page it is on, kept in the address. So they
 * survive a reload and the way back, and a link can open a filtered list.
 * `initial` holds the value of every filter that the address does not name.
 */
export function useAddressFilters<Filters extends Record<string, string>>(
  initial: Filters,
) {
  const query = useAddressQuery();
  const filters = Object.fromEntries(
    Object.entries(initial).map(([name, value]) => [
      name,
      query.get(name) ?? value,
    ]),
  ) as Filters;
  const page = Math.max(1, Number.parseInt(query.get("page") ?? "1", 10) || 1);

  /** The address query after some changes. Starts on the first page again. */
  function queryWith(changes: Partial<Filters>): URLSearchParams {
    const next = new URLSearchParams(query);
    for (const [name, value] of Object.entries(changes)) {
      if (value === undefined || value === initial[name]) next.delete(name);
      else next.set(name, value);
    }
    next.delete("page");
    return next;
  }

  return {
    filters,
    page,
    queryWith,
    setFilters: (changes: Partial<Filters>) =>
      replaceAddressQuery(queryWith(changes)),
    setPage: (page: number) => {
      const next = queryWith({});
      if (page > 1) next.set("page", String(page));
      replaceAddressQuery(next);
    },
  };
}
