import { unwrap } from "@/lib/api/client";
import { setEmailAddresses } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Chooses who is emailed about a ticket. */
export function useSetEmailAddresses(id: string) {
  return useChange((addresses: string[]) =>
    unwrap(setEmailAddresses({ path: { id }, body: { addresses } })),
  );
}
