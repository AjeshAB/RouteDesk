import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTaxCategories } from "@/lib/api/generated";

/** Tax categories with every rate they had. */
export function useTaxCategories() {
  return useQuery({
    queryKey: ["tax-categories"],
    queryFn: () => unwrap(listTaxCategories()),
  });
}
