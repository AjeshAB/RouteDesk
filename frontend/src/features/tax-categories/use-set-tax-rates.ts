import { unwrap } from "@/lib/api/client";
import { setTaxRates, type RateSetInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Sets the rates of a tax category from a day on. */
export function useSetTaxRates(id: string) {
  return useChange((body: RateSetInput) =>
    unwrap(setTaxRates({ path: { id }, body })),
  );
}
