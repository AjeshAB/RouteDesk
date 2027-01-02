"use client";

import { RefreshCw } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { FormDialog } from "@/components/ui/form-dialog";
import type { Ticket } from "@/lib/api/generated";

import { TicketSearch } from "./ticket-search";
import { useMergeTicket } from "./use-merge-ticket";

/** Merges a repeated ticket into the one that goes on, and opens that one. */
export function MergeDialog({
  ticket,
  onClose,
}: {
  ticket: Ticket;
  onClose: () => void;
}) {
  const router = useRouter();
  const merge = useMergeTicket(ticket.id);
  const [target, setTarget] = useState<{ id: string; name: string } | null>(
    null,
  );
  return (
    <FormDialog
      title={`Merge ${ticket.code}`}
      submitLabel="Merge"
      isBusy={merge.isPending}
      isIncomplete={!target}
      error={merge.error}
      onSubmit={() =>
        target &&
        merge.mutate(target.id, {
          onSuccess: ({ id }) => {
            onClose();
            router.push(`/operations/tickets/${id}`);
          },
        })
      }
      onClose={onClose}
    >
      <p>
        Choose the ticket that goes on. Notes and files of {ticket.code} move
        there and stay there, and {ticket.code} is closed.
      </p>
      {target ? (
        <div className="flex flex-wrap items-center justify-between gap-3">
          <span className="font-medium">{target.name}</span>
          <Button icon={RefreshCw} onClick={() => setTarget(null)}>
            Choose another
          </Button>
        </div>
      ) : (
        <TicketSearch
          exceptId={ticket.id}
          onPick={(id, name) => setTarget({ id, name })}
        />
      )}
    </FormDialog>
  );
}
