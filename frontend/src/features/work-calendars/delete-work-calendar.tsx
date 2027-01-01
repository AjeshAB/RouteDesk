"use client";

import { DeleteButton } from "@/components/ui/delete-button";

import { useDeleteWorkCalendar } from "./use-delete-work-calendar";

/** Removes a calendar after asking. */
export function DeleteWorkCalendar({ id, name }: { id: string; name: string }) {
  const removal = useDeleteWorkCalendar(id);
  return (
    <DeleteButton noun="calendar" name={name} removal={removal}>
      A calendar that time targets use cannot be deleted.
    </DeleteButton>
  );
}
