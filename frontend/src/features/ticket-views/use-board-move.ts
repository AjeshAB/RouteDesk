"use client";

import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { TicketField } from "@/lib/api/generated";
import { playSound } from "@/lib/sounds/play-sound";

import { moveTicket, type TicketMove } from "./move-ticket";
import { TICKET_GROUPS_KEY } from "./use-ticket-groups";

/**
 * Moves cards on the board. The card is in its new column at once, and returns
 * if the server refuses, with the reason in `error`.
 */
export function useBoardMove(field: TicketField) {
  const queryClient = useQueryClient();
  const [pending, setPending] = useState<TicketMove | null>(null);
  const [error, setError] = useState<unknown>(null);

  async function move(next: TicketMove) {
    setError(null);
    setPending(next);
    try {
      await moveTicket(field, next);
      playSound("status");
    } catch (problem) {
      setError(problem);
      playSound("error");
    }
    await queryClient.invalidateQueries({ queryKey: TICKET_GROUPS_KEY });
    setPending(null);
    void queryClient.invalidateQueries();
  }

  return { pending, error, move };
}
