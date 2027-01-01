"use client";

import { Checkbox } from "@/components/ui/checkbox";
import type { AlertRecipients } from "@/lib/api/generated";

interface TicketRecipientsProps {
  value: AlertRecipients;
  onChange: (value: AlertRecipients) => void;
}

/** The people of the ticket who can be told about it. */
export function TicketRecipients({ value, onChange }: TicketRecipientsProps) {
  return (
    <div>
      <Checkbox
        label="Whoever works on the ticket"
        description="While nobody does, the Leads of its team are told."
        isChecked={value.ticket_assignees ?? false}
        onChange={(isOn) => onChange({ ...value, ticket_assignees: isOn })}
      />
      <Checkbox
        label="Whoever follows the ticket"
        isChecked={value.ticket_followers ?? false}
        onChange={(isOn) => onChange({ ...value, ticket_followers: isOn })}
      />
      <Checkbox
        label="The Leads of its team"
        isChecked={value.ticket_leads ?? false}
        onChange={(isOn) => onChange({ ...value, ticket_leads: isOn })}
      />
    </div>
  );
}
