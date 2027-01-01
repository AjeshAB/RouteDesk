"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FormDialog } from "@/components/ui/form-dialog";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import type { ItemDialogProps } from "@/components/ui/settings-list";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { PLACEHOLDER_HINT } from "@/features/saved-replies/placeholder-hint";
import { FilterPanel } from "@/features/ticket-views/filter-panel";
import { useTicketFields } from "@/features/ticket-views/use-ticket-fields";
import { ApiError } from "@/lib/api/api-error";
import type {
  RuleField,
  RuleTrigger,
  TicketCondition,
  TicketRule,
  TicketRuleInput,
} from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

import { startAction } from "./action-kinds";
import { ActionsField } from "./actions-field";
import { RULE_FIELDS, TRIGGERS } from "./triggers";
import { useSaveTicketRule } from "./use-save-ticket-rule";

/** When a rule acts, for which tickets, and what it does. */
export function TicketRuleDialog({
  item,
  onClose,
}: ItemDialogProps<TicketRule>) {
  const save = useSaveTicketRule(item?.id);
  const fields = useTicketFields();
  const [values, setValue] = useFormState<TicketRuleInput>(
    item ?? {
      name: "",
      is_active: true,
      trigger: "created",
      actions: [startAction("priority")],
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New rule"}
      submitLabel={item ? "Save changes" : "Add rule"}
      isBusy={save.isPending}
      isIncomplete={!fields.data}
      isWide
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <ErrorAlert error={fields.error} />
      <TextField
        label="Name"
        hint="The timeline of a ticket shows it next to what the rule did."
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <div className="grid gap-4 sm:grid-cols-2">
        <SelectField
          label="When"
          options={Object.entries(TRIGGERS).map(([value, label]) => ({
            value,
            label,
          }))}
          value={values.trigger}
          onChange={(trigger) => setValue("trigger", trigger as RuleTrigger)}
        />
        {values.trigger === "silent" && (
          <TextField
            label="Hours without any activity"
            hint="Every hour counts, also at night."
            type="number"
            min={1}
            required
            error={error?.fields.after_hours}
            value={values.after_hours}
            onChange={(text) => setValue("after_hours", toNumber(text))}
          />
        )}
      </div>
      {values.trigger === "changed" && (
        <OptionCheckboxes
          legend="Only when one of these changed"
          options={RULE_FIELDS}
          value={values.changed_fields ?? []}
          onChange={(ids) => setValue("changed_fields", ids as RuleField[])}
        />
      )}
      <div>
        <p className="mb-1.5 font-medium">Which tickets</p>
        <FilterPanel
          fields={fields.data ?? []}
          value={(values.conditions ?? []) as Required<TicketCondition>[]}
          emptyMessage="Every ticket."
          hasReader={false}
          onChange={(conditions) => setValue("conditions", conditions)}
        />
        {error?.fields.conditions && (
          <p className="text-bad mt-1.5 text-sm">{error.fields.conditions}</p>
        )}
      </div>
      <div>
        <p className="mb-1.5 font-medium">What it does</p>
        <ActionsField
          value={values.actions}
          error={error?.fields.actions}
          onChange={(actions) => setValue("actions", actions)}
        />
        <p className="text-ink-muted mt-1.5 text-sm">
          In notes and messages: {PLACEHOLDER_HINT}
        </p>
      </div>
      <Checkbox
        label="In use"
        description="Unticking stops the rule without deleting it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
