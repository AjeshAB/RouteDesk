import { unwrap } from "@/lib/api/client";
import {
  createSeller,
  updateSeller,
  type SellerInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds one of our companies, or changes the one with this id. */
export function useSaveSeller(id?: string) {
  return useChange((body: SellerInput) =>
    unwrap(id ? updateSeller({ path: { id }, body }) : createSeller({ body })),
  );
}
