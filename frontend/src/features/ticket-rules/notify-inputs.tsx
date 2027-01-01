"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { MultiSelect } from "@/components/ui/multi-select";
import { Select } from "@/components/ui/select";
import { TextArea } from "@/components/ui/text-area";
import type { FieldChoice } from "@/features/ticket-views/use-field-choices";
import type { RuleAction } from "@/lib/api/generated";

type NotifyAction = Extract<RuleAction, { kind: "notify" }>;

interface NotifyInputsProps {
  value: NotifyAction;
  teams: FieldChoice[];
  people: FieldChoice[];
  onChange: (value: NotifyAction) => void;
}

/** Whom a rule tells, and what. */
export function NotifyInputs({
  value,
  teams,
  people,
  onChange,
}: NotifyInputsProps) {
  return (
    <div className="flex flex-col gap-2">
      <Checkbox
        label="Whoever works on the ticket"
        isChecked={value.assignees ?? false}
        onChange={(assignees) => onChange({ ...value, assignees })}
      />
      <Select
        aria-label="Leads of a team"
        value={value.leads_of ?? ""}
        onChange={(id) => onChange({ ...value, leads_of: id || null })}
        emptyLabel="No Leads"
        options={teams.map((team) => ({
          value: team.value,
          label: `Leads of ${team.label}`,
        }))}
      />
      <MultiSelect
        label="Other people"
        placeholder="No other people"
        options={people}
        value={value.user_ids ?? []}
        onChange={(user_ids) => onChange({ ...value, user_ids })}
      />
      <TextArea
        aria-label="What they are told"
        placeholder="What they are told"
        required
        value={value.text}
        onChange={(event) => onChange({ ...value, text: event.target.value })}
      />
    </div>
  );
}
