"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { ListField } from "@/components/ui/list-field";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { DetailInput } from "@/features/fields/detail-input";
import { useRecordFields } from "@/features/fields/use-record-fields";
import { useTicketOptions } from "@/features/tickets/use-ticket-options";
import type {
  Details,
  Ticket,
  TicketChange,
  TicketsChanged,
} from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import type { BulkAction } from "./bulk-actions";
import { useChangeTickets } from "./use-change-tickets";
import { useFieldChoices } from "./use-field-choices";

interface BulkDialogProps {
  action: BulkAction;
  tickets: Ticket[];
  onClose: () => void;
  onChanged: (result: TicketsChanged) => void;
}

/** Asks for the new value and gives it to every ticked ticket. */
export function BulkDialog({
  action,
  tickets,
  onClose,
  onChanged,
}: BulkDialogProps) {
  const change = useChangeTickets();
  const choicesOf = useFieldChoices();
  const fields = useRecordFields("ticket").flatMap((group) => group.fields);
  const statuses = useTicketOptions().data?.statuses ?? [];
  const [value, setValue] = useState("");
  const [list, setList] = useState<string[]>([]);
  const [note, setNote] = useState("");
  const [details, setDetails] = useState<Details>({});
  const { key } = action;
  const choices = (field: string) =>
    choicesOf({ key: field, kind: "choice", options: [] }).filter(
      (choice) => !choice.isOld,
    );
  const status = statuses.find((item) => item.id === value);
  const needed = fields.filter((field) =>
    status?.required_fields?.includes(field.key),
  );

  /** The change as the API takes it. */
  function build(): TicketChange {
    switch (key) {
      case "status":
        return {
          kind: key,
          status_id: value,
          note: note || null,
          // An empty input must not remove what a ticket has already.
          details: Object.fromEntries(
            Object.entries(details).filter(
              ([, item]) => item || item === false,
            ),
          ),
        };
      case "priority":
        return { kind: key, priority_id: value };
      case "type":
        return { kind: key, type_id: value };
      case "team":
        return { kind: key, team_id: value || null };
      case "assignees":
        return { kind: key, user_ids: list };
      default:
        return { kind: key, tags: list };
    }
  }

  const isList = ["assignees", "add_tags", "remove_tags"].includes(key);
  const used = [...new Set(tickets.flatMap((ticket) => ticket.tags))];
  return (
    <FormDialog
      title={`${action.label}: ${plural(tickets.length, "ticket")}`}
      submitLabel={action.label}
      submitIcon={action.icon}
      isBusy={change.isPending}
      isIncomplete={key.endsWith("tags") && list.length === 0}
      error={change.error}
      onSubmit={() =>
        change.mutate(
          { ticket_ids: tickets.map(({ id }) => id), change: build() },
          { onSuccess: onChanged },
        )
      }
      onClose={onClose}
    >
      {!isList && (
        <SelectField
          label={key === "team" ? "New team" : `New ${key}`}
          emptyLabel={key === "team" ? "No team" : "Choose"}
          required={key !== "team"}
          options={choices(key)}
          value={value}
          onChange={setValue}
        />
      )}
      {key === "assignees" && (
        <>
          <p className="text-ink-muted">
            These people replace whoever has the tickets now. Tick nobody to
            leave them free.
          </p>
          <OptionCheckboxes
            legend="Assign to"
            options={choices("assignees").map((choice) => ({
              id: choice.value,
              name: choice.label,
            }))}
            value={list}
            onChange={setList}
          />
        </>
      )}
      {key === "add_tags" && (
        <ListField
          label="Tags"
          hint="Put a comma between two tags."
          value={list}
          onChange={setList}
        />
      )}
      {key === "remove_tags" &&
        (used.length === 0 ? (
          <p>None of these tickets has a tag.</p>
        ) : (
          <OptionCheckboxes
            legend="Tags to remove"
            options={used.map((tag) => ({ id: tag, name: tag }))}
            value={list}
            onChange={setList}
          />
        ))}
      {needed.map((field) => (
        <DetailInput
          key={field.key}
          field={field}
          value={details[field.key]}
          onChange={(next) => setDetails({ ...details, [field.key]: next })}
        />
      ))}
      {key === "status" && (
        <TextAreaField
          label={status?.requires_note ? "Note" : "Note (optional)"}
          hint="It is added to each ticket. Only staff can see it."
          required={status?.requires_note}
          value={note}
          onChange={setNote}
        />
      )}
    </FormDialog>
  );
}
