import { unwrap } from "@/lib/api/client";
import { deleteBillingProfile } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a billing profile. */
export function useDeleteBillingProfile(id: string) {
  return useChange(
    () => unwrap(deleteBillingProfile({ path: { id } })),
    "delete",
  );
}
