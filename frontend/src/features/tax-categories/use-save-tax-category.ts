import { unwrap } from "@/lib/api/client";
import {
  createTaxCategory,
  updateTaxCategory,
  type TaxCategoryInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a tax category, or changes the one with this id. */
export function useSaveTaxCategory(id?: string) {
  return useChange((body: TaxCategoryInput) =>
    unwrap(
      id
        ? updateTaxCategory({ path: { id }, body })
        : createTaxCategory({ body }),
    ),
  );
}
