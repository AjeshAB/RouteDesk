import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  summariseExpenses,
  type SummariseExpensesData,
} from "@/lib/api/generated";

/** What the expenses that match come to. */
export function useExpenseSummary(
  query: NonNullable<SummariseExpensesData["query"]>,
) {
  return useQuery({
    queryKey: ["expenses", "summary", query],
    queryFn: () => unwrap(summariseExpenses({ query })),
    placeholderData: keepPreviousData,
  });
}
