"use client";

import { Save } from "lucide-react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { ApiError } from "@/lib/api/api-error";
import type {
  TicketEmailMessage,
  TicketEmailSettings,
  TicketType,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { EMAIL_EVENTS } from "./email-events";
import { useSaveTicketEmailSettings } from "./use-save-ticket-email-settings";

/** In the order in which a ticket goes through them. */
const ORDER = ["received", "added", "replied", "closed"] as const;

/** Chooses which emails customers get, their texts, and who can raise tickets. */
export function MessagesForm({
  settings,
  types,
}: {
  settings: TicketEmailSettings;
  types: TicketType[];
}) {
  const save = useSaveTicketEmailSettings();
  const [values, setValue] = useFormState(settings);
  const error = save.error ? ApiError.from(save.error) : null;
  const change = (message: TicketEmailMessage) =>
    setValue(
      "messages",
      values.messages.map((item) =>
        item.event === message.event ? message : item,
      ),
    );
  return (
    <Panel title="Emails to and from customers">
      <form
        onSubmit={(event) => {
          event.preventDefault();
          save.mutate(values);
        }}
        className="flex flex-col gap-4"
      >
        <h3 className="font-semibold">Email customers when</h3>
        {ORDER.map((event) => {
          const message = values.messages.find((item) => item.event === event);
          const { label, hint } = EMAIL_EVENTS[event];
          return (
            message && (
              <div key={event} className="flex flex-col gap-3">
                <Checkbox
                  label={label}
                  isChecked={message.is_on}
                  onChange={(isOn) => change({ ...message, is_on: isOn })}
                />
                {message.is_on && (
                  <TextAreaField
                    label="Text of this email"
                    hint={hint}
                    required
                    rows={event === "replied" ? 3 : 7}
                    error={error?.fields[`text_${event}`]}
                    value={message.text}
                    onChange={(text) => change({ ...message, text })}
                  />
                )}
              </div>
            )
          );
        })}
        <p className="text-ink-muted text-sm">
          The subject is always the number and subject of the ticket. A line
          below the text explains how to answer.
        </p>
        <h3 className="font-semibold">Tickets raised by email</h3>
        <div className="grid gap-4 md:grid-cols-2">
          <SelectField
            label="Type of these tickets"
            hint="It decides the team and the priority."
            error={error?.fields.type_id}
            options={types
              .filter((type) => type.is_active || type.id === values.type_id)
              .map((type) => ({ value: type.id, label: type.name }))}
            value={values.type_id}
            onChange={(id) => setValue("type_id", id)}
          />
          <SelectField
            label="Who can raise them"
            hint="People who are in a ticket can always answer in it."
            options={[
              { value: "anyone", label: "Anyone" },
              { value: "known", label: "Only logins and contacts" },
            ]}
            value={values.accepts_anyone ? "anyone" : "known"}
            onChange={(who) => setValue("accepts_anyone", who === "anyone")}
          />
        </div>
        <ErrorAlert error={error} />
        {save.isSuccess && <Alert tone="good">Saved.</Alert>}
        <div className="flex justify-end">
          <Button
            icon={Save}
            type="submit"
            look="primary"
            isBusy={save.isPending}
          >
            Save changes
          </Button>
        </div>
      </form>
    </Panel>
  );
}
