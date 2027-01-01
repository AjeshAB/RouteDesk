import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listExpenses, type ListExpensesData } from "@/lib/api/generated";

/** One page of expenses, newest first. */
export function useExpenses(query: NonNullable<ListExpensesData["query"]>) {
  return useQuery({
    queryKey: ["expenses", "list", query],
    queryFn: () => unwrap(listExpenses({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}
