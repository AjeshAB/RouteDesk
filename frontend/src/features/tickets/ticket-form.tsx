"use client";

import { useState } from "react";

import { Checkbox } from "@/components/ui/checkbox";
import { FormFooter } from "@/components/ui/form-footer";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { DetailsForm } from "@/features/fields/details-form";
import { ApiError } from "@/lib/api/api-error";
import type { Team, TicketInput, TicketOptions } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { LinkTicketsNotice } from "./link-tickets-notice";
import { placeInput, type Place } from "./place";
import { PlacePicker } from "./place-picker";

interface TicketFormProps {
  initial: TicketInput;
  initialPlace?: Place | null;
  /** A new ticket takes the team and priority of its type. */
  isNew?: boolean;
  options: TicketOptions;
  teams: Team[];
  submitLabel: string;
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
  onSubmit: (ticket: TicketInput) => void;
}

/** Lists what is in use, and what the ticket has already. */
function offered(
  items: { id: string; name: string; is_active: boolean }[],
  current: string | null | undefined,
) {
  return items
    .filter((item) => item.is_active || item.id === current)
    .map((item) => ({ value: item.id, label: item.name }));
}

/** What a ticket is about, who gets it and its details. */
export function TicketForm({
  initial,
  initialPlace = null,
  isNew = false,
  options,
  teams,
  submitLabel,
  cancelHref,
  isBusy,
  error: rawError,
  onSubmit,
}: TicketFormProps) {
  const [values, setValue] = useFormState(initial);
  const [place, setPlace] = useState<Place | null>(initialPlace);
  const error = rawError ? ApiError.from(rawError) : null;
  const type = options.types.find((item) => item.id === values.type_id);

  function changeType(id: string) {
    setValue("type_id", id);
    const next = options.types.find((item) => item.id === id);
    if (!isNew || !next) return;
    setValue("priority_id", next.default_priority_id);
    setValue("team_id", next.default_team_id);
    setValue("is_for_customer", next.is_for_customers);
  }

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit({
          ...values,
          ...placeInput(place),
          // Without a project there is no customer.
          is_for_customer: Boolean(place && values.is_for_customer),
        });
      }}
      className="flex flex-col gap-4"
    >
      <Panel title="Ticket">
        <div className="grid gap-4 md:grid-cols-3">
          <SelectField
            label="Type"
            hint={type?.description}
            required
            error={error?.fields.type_id}
            options={offered(options.types, initial.type_id)}
            value={values.type_id}
            onChange={changeType}
          />
          <SelectField
            label="Priority"
            required
            error={error?.fields.priority_id}
            options={offered(options.priorities, initial.priority_id)}
            value={values.priority_id}
            onChange={(id) => setValue("priority_id", id)}
          />
          <SelectField
            label="Team"
            emptyLabel="No team"
            error={error?.fields.team_id}
            options={offered(teams, initial.team_id)}
            value={values.team_id}
            onChange={(id) => setValue("team_id", id || null)}
          />
        </div>
        <TextField
          label="Subject"
          hint="One line that says what is wrong or needed."
          required
          error={error?.fields.subject}
          value={values.subject}
          onChange={(subject) => setValue("subject", subject)}
        />
        <TextAreaField
          label="Description"
          error={error?.fields.description}
          value={values.description}
          onChange={(text) => setValue("description", text)}
        />
      </Panel>
      <PlacePicker value={place} onChange={setPlace} />
      {isNew && place?.kind === "link" && (
        <LinkTicketsNotice linkId={place.id} />
      )}
      {place && (
        <Panel title="Customer">
          <Checkbox
            label="The customer sees this ticket"
            description="They can read the subject, the description, the status and your replies, and answer. Notes, team and priority stay with staff."
            isChecked={values.is_for_customer ?? false}
            onChange={(isSeen) => setValue("is_for_customer", isSeen)}
          />
        </Panel>
      )}
      <DetailsForm
        record="ticket"
        hiddenKeys={type?.hidden_fields}
        value={values.details ?? {}}
        errors={error?.fields}
        onChange={(details) => setValue("details", details)}
      />
      <FormFooter
        submitLabel={submitLabel}
        cancelHref={cancelHref}
        isBusy={isBusy}
        error={error}
      />
    </form>
  );
}
