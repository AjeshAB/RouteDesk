"use client";

import { DeleteButton } from "@/components/ui/delete-button";

import { useDeleteEmailReport } from "./use-delete-email-report";

/** Removes a report after asking. */
export function DeleteEmailReport({ id, name }: { id: string; name: string }) {
  const removal = useDeleteEmailReport(id);
  return (
    <DeleteButton noun="report" name={name} removal={removal}>
      Nobody gets it any more, and emails of it that still wait are not sent. To
      stop it for a while, switch it off instead.
    </DeleteButton>
  );
}
