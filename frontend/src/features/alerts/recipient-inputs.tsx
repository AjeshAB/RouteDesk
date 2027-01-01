"use client";

import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { ListField } from "@/components/ui/list-field";
import type { AlertEventInfo, AlertRecipients } from "@/lib/api/generated";

import { TicketRecipients } from "./ticket-recipients";
import { useRecipientOptions } from "./use-recipient-options";

interface RecipientInputsProps {
  value: AlertRecipients;
  event: AlertEventInfo;
  /** Whether these people are only told when nobody reacts: never customers. */
  isEscalation?: boolean;
  emailsError?: string;
  onChange: (value: AlertRecipients) => void;
}

/** Who is told: staff by role or name, contacts, and other addresses. */
export function RecipientInputs({
  value,
  event,
  isEscalation = false,
  emailsError,
  onChange,
}: RecipientInputsProps) {
  const options = useRecipientOptions();
  return (
    <>
      <ErrorAlert error={options.error} />
      {event.is_personal && (
        <p className="text-ink-muted">
          The people concerned are always told. Here you can add others.
        </p>
      )}
      {event.is_about_tickets && (
        <TicketRecipients value={value} onChange={onChange} />
      )}
      <OptionCheckboxes
        legend="Everyone with the role"
        options={options.data?.roles ?? []}
        value={value.role_ids ?? []}
        onChange={(role_ids) => onChange({ ...value, role_ids })}
      />
      <OptionCheckboxes
        legend="People"
        options={options.data?.users ?? []}
        value={value.user_ids ?? []}
        onChange={(user_ids) => onChange({ ...value, user_ids })}
      />
      {/* Customers read about tickets in their portal. */}
      {!event.is_about_tickets && (
        <ListField
          label="Customer contacts for"
          hint="Words from the purpose of a contact, such as billing, technical. Only contacts of that project, location or link get the email."
          value={value.contact_purposes ?? []}
          onChange={(contact_purposes) =>
            onChange({ ...value, contact_purposes })
          }
        />
      )}
      {event.event === "invoice_due" && !isEscalation && (
        <Checkbox
          label="The customer's invoice addresses"
          description="The email addresses on the billing profile."
          isChecked={value.invoice_emails ?? false}
          onChange={(invoice_emails) => onChange({ ...value, invoice_emails })}
        />
      )}
      <ListField
        label="Other email addresses"
        hint="Put a comma between them."
        error={emailsError}
        value={value.emails ?? []}
        onChange={(emails) => onChange({ ...value, emails })}
      />
    </>
  );
}
