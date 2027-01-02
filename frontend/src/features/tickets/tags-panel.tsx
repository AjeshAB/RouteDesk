"use client";

import { Pencil } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { SideSection } from "@/components/ui/side-section";
import type { Ticket } from "@/lib/api/generated";

import { TagsDialog } from "./tags-dialog";

/** The free labels of a ticket, as a part of its side column. */
export function TagsPanel({
  ticket,
  canEdit,
}: {
  ticket: Ticket;
  canEdit: boolean;
}) {
  const [isEditing, setIsEditing] = useState(false);
  return (
    <SideSection
      title="Tags"
      actions={
        canEdit && (
          <Button
            icon={Pencil}
            look="quiet"
            size="small"
            onClick={() => setIsEditing(true)}
          >
            Change<span className="sr-only"> tags</span>
          </Button>
        )
      }
    >
      {ticket.tags.length === 0 ? (
        <p className="text-ink-muted text-sm">No tags.</p>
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
    </SideSection>
  );
}
