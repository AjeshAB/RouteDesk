"use client";

import { ListField } from "@/components/ui/list-field";
import { MultiSelect } from "@/components/ui/multi-select";
import { Select } from "@/components/ui/select";
import { TextArea } from "@/components/ui/text-area";
import { useSavedReplies } from "@/features/saved-replies/use-saved-replies";
import {
  useFieldChoices,
  type FieldChoice,
} from "@/features/ticket-views/use-field-choices";
import type { RuleAction } from "@/lib/api/generated";

import { DetailActionInput } from "./detail-action-input";
import { NotifyInputs } from "./notify-inputs";

interface ActionInputProps {
  value: RuleAction;
  onChange: (action: RuleAction) => void;
}

/** The inputs that fit what a rule does. */
export function ActionInput({ value, onChange }: ActionInputProps) {
  const choicesOf = useFieldChoices();
  const replies = useSavedReplies().data ?? [];
  const choices = (key: string) =>
    choicesOf({ key, kind: "choice", options: [] });
  const select = (
    label: string,
    chosen: string,
    options: FieldChoice[],
    build: (id: string) => RuleAction,
  ) => (
    <Select
      aria-label={label}
      required
      value={chosen}
      onChange={(event) => onChange(build(event.target.value))}
    >
      <option value="">Choose</option>
      {options
        .filter((option) => !option.isOld || option.value === chosen)
        .map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
    </Select>
  );
  switch (value.kind) {
    case "priority":
      return select(
        "Priority",
        value.priority_id,
        choices("priority"),
        (id) => ({ ...value, priority_id: id }),
      );
    case "team":
      return select("Team", value.team_id, choices("team"), (id) => ({
        ...value,
        team_id: id,
      }));
    case "status":
      return select("Status", value.status_id, choices("status"), (id) => ({
        ...value,
        status_id: id,
      }));
    case "reply":
      return select(
        "Saved reply",
        value.saved_reply_id,
        replies.map(({ id, name }) => ({ value: id, label: name })),
        (id) => ({ ...value, saved_reply_id: id }),
      );
    case "assign":
      return (
        <MultiSelect
          label="People"
          placeholder="Choose people"
          options={choices("assignees")}
          value={value.user_ids}
          onChange={(user_ids) => onChange({ ...value, user_ids })}
        />
      );
    case "add_tags":
      return (
        <ListField
          label="Tags"
          hint="Put a comma between two tags."
          value={value.tags}
          onChange={(tags) => onChange({ ...value, tags })}
        />
      );
    case "note":
      return (
        <TextArea
          aria-label="Text of the note"
          placeholder="Only staff read it"
          required
          value={value.text}
          onChange={(event) => onChange({ ...value, text: event.target.value })}
        />
      );
    case "details":
      return (
        <DetailActionInput
          value={value.details}
          onChange={(details) => onChange({ ...value, details })}
        />
      );
    case "notify":
      return (
        <NotifyInputs
          value={value}
          teams={choices("team")}
          people={choices("assignees")}
          onChange={onChange}
        />
      );
  }
}
