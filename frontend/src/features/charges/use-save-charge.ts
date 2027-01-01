import { unwrap } from "@/lib/api/client";
import {
  createCharge,
  updateCharge,
  type ChargeInput,
  type ChargeOwner,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a charge to a record, or changes the one with this id. */
export function useSaveCharge(owner: ChargeOwner, id?: string) {
  return useChange((charge: ChargeInput) =>
    unwrap(
      id
        ? updateCharge({ path: { id }, body: charge })
        : createCharge({ body: { owner, charge } }),
    ),
  );
}
