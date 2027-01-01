"use client";

import { useState } from "react";

import { FormFooter } from "@/components/ui/form-footer";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { DetailsForm } from "@/features/fields/details-form";
import { useRecordFields } from "@/features/fields/use-record-fields";
import { placeInput, type Place } from "@/features/tickets/place";
import { PlacePicker } from "@/features/tickets/place-picker";
import { ApiError } from "@/lib/api/api-error";
import type {
  CustomerTicketInput,
  CustomerTicketType,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { CustomerLinkNotice } from "./customer-link-notice";

interface CustomerTicketFormProps {
  types: CustomerTicketType[];
  initialPlace: Place | null;
  isBusy: boolean;
  error: unknown;
  onSubmit: (ticket: CustomerTicketInput) => void;
}

/** What a customer says when they raise a ticket. */
export function CustomerTicketForm({
  types,
  initialPlace,
  isBusy,
  error: rawError,
  onSubmit,
}: CustomerTicketFormProps) {
  const [values, setValue] = useFormState<CustomerTicketInput>({
    type_id: (types.length === 1 && types[0]?.id) || "",
    subject: "",
  });
  const [place, setPlace] = useState(initialPlace);
  const error = rawError ? ApiError.from(rawError) : null;
  const type = types.find((item) => item.id === values.type_id);
  const hasDetails =
    useRecordFields("ticket", type?.hidden_fields).length > 0 && type;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit({ ...values, ...placeInput(place) });
      }}
      className="flex flex-col gap-4"
    >
      <PlacePicker
        value={place}
        isRequired
        error={error?.fields.project_id}
        onChange={setPlace}
      />
      {place?.kind === "link" && <CustomerLinkNotice linkId={place.id} />}
      <Panel title="Your request">
        <SelectField
          label="What kind of request is it?"
          hint={type?.description}
          required
          emptyLabel="Choose"
          error={error?.fields.type_id}
          options={types.map(({ id, name }) => ({ value: id, label: name }))}
          value={values.type_id}
          onChange={(id) => setValue("type_id", id)}
        />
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
          hint="When it started and what you tried, for example. You can add files afterwards."
          error={error?.fields.description}
          value={values.description}
          onChange={(text) => setValue("description", text)}
        />
      </Panel>
      {hasDetails && (
        <DetailsForm
          record="ticket"
          hiddenKeys={type.hidden_fields}
          value={values.details ?? {}}
          errors={error?.fields}
          onChange={(details) => setValue("details", details)}
        />
      )}
      <FormFooter
        submitLabel="Raise ticket"
        cancelHref="/customer/tickets"
        isBusy={isBusy}
        error={error}
      />
    </form>
  );
}
