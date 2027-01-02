"use client";

import { Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import type { Contact } from "@/lib/api/generated";

import { useDeleteContact } from "./use-delete-contact";

const LINK_LOOK = "text-brand underline-offset-4 hover:underline";

/** One contact. Numbers can be tapped to call. */
export function ContactCard({
  contact,
  canEdit,
  onEdit,
}: {
  contact: Contact;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteContact(contact.id);
  return (
    <li className="border-line flex flex-wrap items-start justify-between gap-3 border-t pt-3">
      <div className="min-w-0">
        <p className="flex flex-wrap items-center gap-2 font-semibold">
          {contact.name}
          {contact.purpose && <Badge>{contact.purpose}</Badge>}
        </p>
        <p className="text-ink-muted text-sm">
          {[contact.job_title, contact.available].filter(Boolean).join(", ")}
        </p>
        <p className="flex flex-wrap gap-x-4">
          {contact.phone && (
            <a href={`tel:${contact.phone}`} className={LINK_LOOK}>
              {contact.phone}
            </a>
          )}
          {contact.whatsapp && <span>WhatsApp {contact.whatsapp}</span>}
          {contact.email && (
            <a href={`mailto:${contact.email}`} className={LINK_LOOK}>
              {contact.email}
            </a>
          )}
        </p>
        {contact.notes && (
          <p className="text-ink-soft whitespace-pre-line">{contact.notes}</p>
        )}
      </div>
      {canEdit && (
        <div className="flex gap-2">
          <Button
            icon={Pencil}
            onClick={onEdit}
            aria-label={`Edit contact ${contact.name}`}
          >
            Edit
          </Button>
          <DeleteButton noun="contact" name={contact.name} removal={removal}>
            Their name and numbers are removed from here.
          </DeleteButton>
        </div>
      )}
    </li>
  );
}
