"use client";

import type { ItemDialogProps } from "@/components/ui/settings-list";
import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FormDialog } from "@/components/ui/form-dialog";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useRecordFields } from "@/features/fields/use-record-fields";
import { useTeams } from "@/features/teams/use-teams";
import { TICKET_ICONS } from "@/features/tickets/ticket-icon";
import { ApiError } from "@/lib/api/api-error";
import type {
  TicketIcon,
  TicketOptions,
  TicketType,
  TicketTypeInput,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { MovesField } from "./moves-field";
import { PositionField } from "./position-field";
import { useSaveTicketType } from "./use-save-ticket-type";

interface TypeDialogProps extends ItemDialogProps<TicketType> {
  options: TicketOptions;
}

/** Everything about a ticket type: where it goes, its statuses and its fields. */
export function TypeDialog({
  item,
  nextPosition,
  options,
  onClose,
}: TypeDialogProps) {
  const save = useSaveTicketType(item?.id);
  const teams = useTeams();
  const fields = useRecordFields("ticket").flatMap((group) => group.fields);
  const statuses = options.statuses.filter((status) => status.is_active);
  const priorities = options.priorities.filter(
    (priority) =>
      priority.is_active || priority.id === item?.default_priority_id,
  );
  const [values, setValue] = useFormState<TicketTypeInput>(
    item ?? {
      name: "",
      description: "",
      icon: "message",
      position: nextPosition,
      default_priority_id: priorities[0]?.id ?? "",
      is_active: true,
    },
  );
  const statusIds = values.status_ids ?? [];
  const hiddenFields = values.hidden_fields ?? [];
  const used = statuses.filter(
    (status) => statusIds.length === 0 || statusIds.includes(status.id),
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New ticket type"}
      submitLabel={item ? "Save changes" : "Add type"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <ErrorAlert error={teams.error} />
      <TextField
        label="Name"
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <TextField
        label="What it is for"
        error={error?.fields.description}
        value={values.description}
        onChange={(text) => setValue("description", text)}
      />
      <div className="grid gap-4 sm:grid-cols-2">
        <SelectField
          label="Team for new tickets"
          emptyLabel="No team"
          error={error?.fields.default_team_id}
          options={(teams.data ?? [])
            .filter((team) => team.is_active)
            .map((team) => ({ value: team.id, label: team.name }))}
          value={values.default_team_id}
          onChange={(id) => setValue("default_team_id", id || null)}
        />
        <SelectField
          label="Priority for new tickets"
          error={error?.fields.default_priority_id}
          options={priorities.map((priority) => ({
            value: priority.id,
            label: priority.name,
          }))}
          value={values.default_priority_id}
          onChange={(id) => setValue("default_priority_id", id)}
        />
        <SelectField
          label="Picture"
          options={Object.entries(TICKET_ICONS).map(([value, { label }]) => ({
            value,
            label,
          }))}
          value={values.icon}
          onChange={(icon) => setValue("icon", icon as TicketIcon)}
        />
        <PositionField
          value={values.position}
          onChange={(position) => setValue("position", position)}
        />
      </div>
      <div>
        <Checkbox
          label="Use every status"
          description="Statuses that you add later are included."
          isChecked={statusIds.length === 0}
          onChange={(isEvery) =>
            setValue("status_ids", isEvery ? [] : statuses.map(({ id }) => id))
          }
        />
        {statusIds.length > 0 && (
          <OptionCheckboxes
            legend="Statuses of this type"
            options={statuses}
            value={statusIds}
            // Without any, the type would use all of them again.
            onChange={(ids) => ids.length > 0 && setValue("status_ids", ids)}
          />
        )}
      </div>
      <MovesField
        statuses={used}
        value={values.moves ?? []}
        onChange={(moves) => setValue("moves", moves)}
      />
      <OptionCheckboxes
        legend="Details it asks for"
        options={fields.map((field) => ({ id: field.key, name: field.label }))}
        value={fields
          .map((field) => field.key)
          .filter((key) => !hiddenFields.includes(key))}
        onChange={(keys) =>
          setValue(
            "hidden_fields",
            fields
              .map((field) => field.key)
              .filter((key) => !keys.includes(key)),
          )
        }
      />
      <Checkbox
        label="For customers"
        description="Customers can raise tickets of this type. They see new ones that staff raise too, unless staff untick that."
        isChecked={values.is_for_customers ?? false}
        onChange={(isForCustomers) =>
          setValue("is_for_customers", isForCustomers)
        }
      />
      <Checkbox
        label="In use"
        description="Unticking hides it from new tickets. Those that have it keep it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
