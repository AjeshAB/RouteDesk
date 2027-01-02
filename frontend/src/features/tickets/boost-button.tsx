"use client";

import { ChevronsUp } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan } from "@/features/auth/current-user-provider";

import { topPriority } from "./top-priority";
import { useBoostTicket } from "./use-boost-ticket";
import { useTicketOptions } from "./use-ticket-options";

interface BoostButtonProps {
  ticket: { id: string; code: string; priority_id: string };
  /** `small` fits in a row of a list. */
  size?: "normal" | "small";
}

/**
 * Raises a ticket to the most urgent priority in one click, for a problem that
 * turns out to be worse than it looked. Hidden where the ticket has it already
 * or the person may not change tickets.
 */
export function BoostButton({ ticket, size = "normal" }: BoostButtonProps) {
  const canEdit = useCan("tickets.edit");
  const options = useTicketOptions();
  const boost = useBoostTicket(ticket.id);
  const top = options.data && topPriority(options.data.priorities);
  if (!canEdit || !top) return null;
  // Stays shown with its answer for a moment after the change went through.
  if (top.id === ticket.priority_id && !boost.error) return null;
  return (
    <>
      <Button
        size={size}
        isBusy={boost.isPending}
        title={`Give ${ticket.code} the priority ${top.name}`}
        onClick={() => boost.mutate()}
      >
        <ChevronsUp aria-hidden className="size-4" />
        Boost
      </Button>
      <ErrorAlert error={boost.error} />
    </>
  );
}
