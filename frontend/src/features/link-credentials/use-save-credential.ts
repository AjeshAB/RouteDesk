import { unwrap } from "@/lib/api/client";
import {
  createCredential,
  updateCredential,
  type CredentialInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a login to a link, or changes the one with this id. */
export function useSaveCredential(linkId: string, id?: string) {
  return useChange((body: CredentialInput) =>
    unwrap(
      id
        ? updateCredential({ path: { id }, body })
        : createCredential({ path: { id: linkId }, body }),
    ),
  );
}
