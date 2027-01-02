"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { Contact, RecordOwner } from "@/lib/api/generated";

import { ContactCard } from "./contact-card";
import { ContactDialog } from "./contact-dialog";
import { useContacts } from "./use-contacts";

/** The people to call about a record. */
export function ContactsPanel({
  owner,
  canEdit,
}: {
  owner: RecordOwner;
  canEdit: boolean;
}) {
  const contacts = useContacts(owner);
  const [editing, setEditing] = useState<Contact | "new" | null>(null);
  return (
    <Panel
      title="Contacts"
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add contact
          </Button>
        )
      }
    >
      <ErrorAlert error={contacts.error} />
      {contacts.isPending && <Loading />}
      {contacts.data?.length === 0 && (
        <p className="text-ink-muted">No contacts yet.</p>
      )}
      {contacts.data && contacts.data.length > 0 && (
        <ul className="flex flex-col gap-3">
          {contacts.data.map((contact) => (
            <ContactCard
              key={contact.id}
              contact={contact}
              canEdit={canEdit}
              onEdit={() => setEditing(contact)}
            />
          ))}
        </ul>
      )}
      {editing && (
        <ContactDialog
          owner={owner}
          contact={editing === "new" ? undefined : editing}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
