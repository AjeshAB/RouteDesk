"use client";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { TicketOptions } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSaveTicketSettings } from "./use-save-ticket-settings";

/** Ticket numbers, and the statuses of new and reopened tickets. */
export function GeneralPanel({ options }: { options: TicketOptions }) {
  const save = useSaveTicketSettings();
  const [values, setValue] = useFormState(options.settings);
  const open = options.statuses
    .filter((status) => status.is_active && status.group === "open")
    .map((status) => ({ value: status.id, label: status.name }));
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <Panel title="New tickets">
      <form
        onSubmit={(event) => {
          event.preventDefault();
          save.mutate(values);
        }}
        className="flex flex-col gap-4"
      >
        <div className="grid gap-4 md:grid-cols-3">
          <TextField
            label="Ticket numbers start with"
            hint="Tickets that exist keep their number."
            required
            maxLength={10}
            error={error?.fields.code_prefix}
            value={values.code_prefix}
            onChange={(prefix) => setValue("code_prefix", prefix)}
          />
          <SelectField
            label="Status of a new ticket"
            error={error?.fields.new_status_id}
            options={open}
            value={values.new_status_id}
            onChange={(id) => setValue("new_status_id", id)}
          />
          <SelectField
            label="Status of a reopened ticket"
            hint="Used when a customer answers a closed ticket, once they can."
            error={error?.fields.reopen_status_id}
            options={open}
            value={values.reopen_status_id}
            onChange={(id) => setValue("reopen_status_id", id)}
          />
        </div>
        <ErrorAlert error={error} />
        {save.isSuccess && <Alert tone="good">Saved.</Alert>}
        <div className="flex justify-end">
          <Button type="submit" look="primary" isBusy={save.isPending}>
            Save changes
          </Button>
        </div>
      </form>
    </Panel>
  );
}
