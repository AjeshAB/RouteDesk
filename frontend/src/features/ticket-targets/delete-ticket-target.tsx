"use client";

import { DeleteButton } from "@/components/ui/delete-button";

import { useDeleteTicketTarget } from "./use-delete-ticket-target";

/** Removes a time target after asking. */
export function DeleteTicketTarget({ id, name }: { id: string; name: string }) {
  const removal = useDeleteTicketTarget(id);
  return (
    <DeleteButton noun="time target" name={name} removal={removal}>
      Open tickets follow the next closest target at once.
    </DeleteButton>
  );
}
