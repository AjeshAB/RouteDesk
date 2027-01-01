"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { ListField } from "@/components/ui/list-field";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { ApiError } from "@/lib/api/api-error";
import type { Ticket } from "@/lib/api/generated";

import { useEmailContacts } from "./use-email-contacts";
import { useSetEmailAddresses } from "./use-set-email-addresses";

/** Ticks people of the project and adds other addresses. */
export function EmailAddressesDialog({
  ticket,
  onClose,
}: {
  ticket: Ticket;
  onClose: () => void;
}) {
  const save = useSetEmailAddresses(ticket.id);
  const contacts = useEmailContacts(ticket.id).data ?? [];
  const [ticked, setTicked] = useState(ticket.email_addresses);
  const [added, setAdded] = useState<string[]>([]);
  const error = save.error ? ApiError.from(save.error) : null;
  const others = ticket.email_addresses.filter(
    (address) => !contacts.some((contact) => contact.address === address),
  );
  const people = [
    ...others.map((address) => ({ id: address, name: address })),
    ...contacts.map(({ name, address }) => ({
      id: address,
      name: `${name}, ${address}`,
    })),
  ];
  return (
    <FormDialog
      title={`Who is emailed about ${ticket.code}`}
      submitLabel="Save"
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate([...ticked, ...added], { onSuccess: onClose })
      }
      onClose={onClose}
    >
      <p className="text-ink-muted">
        They get your replies, but never internal notes. Their answers come back
        into this ticket.
      </p>
      {people.length > 0 && (
        <OptionCheckboxes
          legend="People"
          options={people}
          value={ticked}
          onChange={setTicked}
        />
      )}
      <ListField
        label="Other addresses"
        hint="Put a comma between two addresses."
        error={error?.fields.addresses}
        value={added}
        onChange={setAdded}
      />
    </FormDialog>
  );
}
