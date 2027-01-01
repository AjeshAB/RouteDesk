import { useState } from "react";

/** The filters of a list, and the page it is on. */
export function useListFilters<Filters extends Record<string, string>>(
  initial: Filters,
) {
  const [filters, setFilters] = useState(initial);
  const [page, setPage] = useState(1);

  /** Applies a filter and returns to the first page, where its results start. */
  function setFilter<Name extends keyof Filters>(
    name: Name,
    value: Filters[Name],
  ) {
    setFilters((current) => ({ ...current, [name]: value }));
    setPage(1);
  }

  return { filters, setFilter, page, setPage };
}
