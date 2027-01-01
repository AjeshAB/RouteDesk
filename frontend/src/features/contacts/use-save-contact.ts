import { unwrap } from "@/lib/api/client";
import {
  createContact,
  updateContact,
  type ContactInput,
  type RecordOwner,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a contact to a record, or changes the one with this id. */
export function useSaveContact(owner: RecordOwner, id?: string) {
  return useChange((contact: ContactInput) =>
    unwrap(
      id
        ? updateContact({ path: { id }, body: contact })
        : createContact({ body: { owner, contact } }),
    ),
  );
}
