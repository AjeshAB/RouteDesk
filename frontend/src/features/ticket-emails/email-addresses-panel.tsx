"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Panel } from "@/components/ui/panel";
import type { Ticket } from "@/lib/api/generated";

import { EmailAddressesDialog } from "./email-addresses-dialog";

/** Who is emailed about a ticket. */
export function EmailAddressesPanel({
  ticket,
  canEdit,
}: {
  ticket: Ticket;
  canEdit: boolean;
}) {
  const [isEditing, setIsEditing] = useState(false);
  const addresses = ticket.email_addresses;
  return (
    <Panel
      title="Emailed to"
      actions={
        canEdit &&
        !ticket.merged_into_id && (
          <Button look="quiet" onClick={() => setIsEditing(true)}>
            Change<span className="sr-only"> who is emailed</span>
          </Button>
        )
      }
    >
      {addresses.length === 0 ? (
        <p className="text-ink-muted">Nobody is emailed about this ticket.</p>
      ) : (
        <ul className="flex flex-col gap-1">
          {addresses.map((address) => (
            <li key={address} className="break-words">
              {address}
            </li>
          ))}
        </ul>
      )}
      {addresses.length > 0 && !ticket.emails_replies && (
        <p className="text-ink-muted text-sm">
          Emails for replies are switched off in the ticket settings.
        </p>
      )}
      {isEditing && (
        <EmailAddressesDialog
          ticket={ticket}
          onClose={() => setIsEditing(false)}
        />
      )}
    </Panel>
  );
}
