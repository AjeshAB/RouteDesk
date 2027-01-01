"use client";

import { DeleteButton } from "@/components/ui/delete-button";

import { useDeleteSavedReply } from "./use-delete-saved-reply";

/** Removes a saved reply after asking. */
export function DeleteSavedReply({ id, name }: { id: string; name: string }) {
  const removal = useDeleteSavedReply(id);
  return (
    <DeleteButton noun="saved reply" name={name} removal={removal}>
      Replies that were sent stay as they are. A saved reply that a rule sends
      cannot be deleted.
    </DeleteButton>
  );
}
