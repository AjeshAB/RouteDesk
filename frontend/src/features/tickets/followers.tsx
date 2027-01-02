"use client";

import { Eye, EyeOff } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { SideSection } from "@/components/ui/side-section";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { Ticket } from "@/lib/api/generated";

import { useFollowTicket } from "./use-follow-ticket";

/**
 * Who hears about a ticket without working on it, and a button to join them,
 * as a part of its side column.
 */
export function Followers({ ticket }: { ticket: Ticket }) {
  const me = useCurrentUser().id;
  const follow = useFollowTicket(ticket.id);
  const follows = ticket.followers.some((person) => person.id === me);
  const isMine = ticket.assignees.some((person) => person.id === me);
  const names = ticket.followers.map((person) => person.full_name);
  return (
    <SideSection
      title="Followers"
      actions={
        // Whoever works on it hears about it anyway.
        (follows || !isMine) && (
          <Button
            look="quiet"
            size="small"
            icon={follows ? EyeOff : Eye}
            isBusy={follow.isPending}
            onClick={() => follow.mutate(!follows)}
          >
            {follows ? "Stop following" : "Follow"}
          </Button>
        )
      }
    >
      <p className="text-ink-muted min-w-0 text-sm">
        {names.length > 0 ? names.join(", ") : "Nobody follows this ticket."}
      </p>
      <ErrorAlert error={follow.error} />
    </SideSection>
  );
}
