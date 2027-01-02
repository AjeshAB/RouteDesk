"use client";

import { Save } from "lucide-react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { TicketOptions } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

import { ConnectionFields } from "./connection-fields";
import { LinkDownFields } from "./link-down-fields";
import { PaymentTicketFields } from "./payment-ticket-fields";
import { useSaveTicketSettings } from "./use-save-ticket-settings";

/** Ticket numbers, new and reopened tickets, and tickets that follow a link. */
export function GeneralPanel({ options }: { options: TicketOptions }) {
  const save = useSaveTicketSettings();
  const [values, setValue] = useFormState(options.settings);
  const open = options.statuses
    .filter((status) => status.is_active && status.group === "open")
    .map((status) => ({ value: status.id, label: status.name }));
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <Panel title="How tickets start and go on">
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
            hint="Used when a customer answers a closed ticket."
            error={error?.fields.reopen_status_id}
            options={open}
            value={values.reopen_status_id}
            onChange={(id) => setValue("reopen_status_id", id)}
          />
          <TextField
            label="Days to answer a closed ticket"
            hint="Later, customers raise a new ticket. 0 switches it off."
            type="number"
            min={0}
            required
            error={error?.fields.reopen_days}
            value={values.reopen_days}
            onChange={(text) => setValue("reopen_days", toNumber(text) ?? 0)}
          />
          <TextField
            label="Due soon after (%)"
            hint="Share of a time target after which the team is warned."
            type="number"
            min={10}
            max={99}
            required
            error={error?.fields.warn_percent}
            value={values.warn_percent}
            onChange={(text) => setValue("warn_percent", toNumber(text) ?? 0)}
          />
        </div>
        <h3 className="font-semibold">New connections</h3>
        <ConnectionFields
          types={options.types}
          value={values}
          errors={error?.fields}
          onTypeChange={(id) => setValue("connection_type_id", id)}
          onTeamsChange={(teams) => setValue("stage_teams", teams)}
        />
        <h3 className="font-semibold">Links that are down</h3>
        <LinkDownFields
          types={options.types}
          value={values}
          errors={error?.fields}
          onTypeChange={(id) => setValue("link_down_type_id", id)}
          onMinutesChange={(minutes) => setValue("link_down_minutes", minutes)}
        />
        <h3 className="font-semibold">Payments to ISPs</h3>
        <PaymentTicketFields
          types={options.types}
          value={values}
          errors={error?.fields}
          onTypeChange={(id) => setValue("payment_type_id", id)}
          onDaysChange={(days) => setValue("payment_days", days)}
        />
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
