"use client";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { Ticket } from "@/lib/api/generated";

import { useFollowTicket } from "./use-follow-ticket";

/** Who hears about a ticket without working on it, and a button to join them. */
export function Followers({ ticket }: { ticket: Ticket }) {
  const me = useCurrentUser().id;
  const follow = useFollowTicket(ticket.id);
  const follows = ticket.followers.some((person) => person.id === me);
  const isMine = ticket.assignees.some((person) => person.id === me);
  const names = ticket.followers.map((person) => person.full_name);
  return (
    <div className="border-line flex flex-wrap items-center justify-between gap-2 border-t pt-3">
      <p className="text-ink-muted min-w-0 text-sm">
        {names.length > 0
          ? `Followed by ${names.join(", ")}`
          : "Followed by nobody"}
      </p>
      {/* Whoever works on it hears about it anyway. */}
      {(follows || !isMine) && (
        <Button
          isBusy={follow.isPending}
          onClick={() => follow.mutate(!follows)}
        >
          {follows ? "Stop following" : "Follow"}
        </Button>
      )}
      <ErrorAlert error={follow.error} />
    </div>
  );
}
