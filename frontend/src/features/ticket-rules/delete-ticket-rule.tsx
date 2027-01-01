"use client";

import { DeleteButton } from "@/components/ui/delete-button";

import { useDeleteTicketRule } from "./use-delete-ticket-rule";

/** Removes a rule after asking. */
export function DeleteTicketRule({ id, name }: { id: string; name: string }) {
  const removal = useDeleteTicketRule(id);
  return (
    <DeleteButton noun="rule" name={name} removal={removal}>
      What it did stays in the tickets. To stop it for a while, switch it off
      instead.
    </DeleteButton>
  );
}
