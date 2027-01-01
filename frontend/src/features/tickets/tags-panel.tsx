"use client";

import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Panel } from "@/components/ui/panel";
import type { Ticket } from "@/lib/api/generated";

import { TagsDialog } from "./tags-dialog";

/** The free labels of a ticket. */
export function TagsPanel({
  ticket,
  canEdit,
}: {
  ticket: Ticket;
  canEdit: boolean;
}) {
  const [isEditing, setIsEditing] = useState(false);
  return (
    <Panel
      title="Tags"
      actions={
        canEdit && (
          <Button look="quiet" onClick={() => setIsEditing(true)}>
            Change<span className="sr-only"> tags</span>
          </Button>
        )
      }
    >
      {ticket.tags.length === 0 ? (
        <p className="text-ink-muted">No tags.</p>
      ) : (
        <ul className="flex flex-wrap gap-1.5">
          {ticket.tags.map((tag) => (
            <li key={tag}>
              <Badge>{tag}</Badge>
            </li>
          ))}
        </ul>
      )}
      {isEditing && (
        <TagsDialog ticket={ticket} onClose={() => setIsEditing(false)} />
      )}
    </Panel>
  );
}
