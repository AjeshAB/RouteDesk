import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getExpense } from "@/lib/api/generated";

/** One expense. */
export function useExpense(id: string) {
  return useQuery({
    queryKey: ["expenses", id],
    queryFn: () => unwrap(getExpense({ path: { id } })),
  });
}
