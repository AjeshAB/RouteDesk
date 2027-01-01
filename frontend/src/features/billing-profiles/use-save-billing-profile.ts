import { unwrap } from "@/lib/api/client";
import {
  createBillingProfile,
  updateBillingProfile,
  type BillingProfileInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a billing profile to a project, or changes the one with this id. */
export function useSaveBillingProfile(projectId: string, id?: string) {
  return useChange((body: BillingProfileInput) =>
    unwrap(
      id
        ? updateBillingProfile({ path: { id }, body })
        : createBillingProfile({ path: { id: projectId }, body }),
    ),
  );
}
