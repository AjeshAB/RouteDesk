"use client";

import type { SelectOption } from "@/components/ui/select-option";
import { STAGES } from "@/features/links/link-stage";
import { useTeams } from "@/features/teams/use-teams";
import { STATUS_GROUPS } from "@/features/ticket-settings/status-groups";
import { TIME_STATES } from "@/features/tickets/time-states";
import { useTicketOptions } from "@/features/tickets/use-ticket-options";
import { useTicketPeople } from "@/features/tickets/use-ticket-people";
import { useTicketTags } from "@/features/tickets/use-ticket-tags";
import type { TicketField } from "@/lib/api/generated";

/** A value that a field can have. */
export interface FieldChoice extends SelectOption {
  /** Switched off. Older tickets can still have it. */
  isOld?: boolean;
}

/** Turns entries with a name into choices. */
function named(
  items: { id: string; name: string; is_active: boolean }[] | undefined,
): FieldChoice[] {
  return (items ?? []).map(({ id, name, is_active }) => ({
    value: id,
    label: is_active ? name : `${name} (switched off)`,
    isOld: !is_active,
  }));
}

/** Looks up which values a field can have, in their order. */
export function useFieldChoices(): (
  field: Pick<TicketField, "key" | "kind" | "options">,
) => FieldChoice[] {
  const options = useTicketOptions().data;
  const teams = useTeams().data;
  const people = useTicketPeople().data;
  const tags = useTicketTags().data;
  return ({ key, kind, options: own }) => {
    switch (key) {
      case "status":
        return named(options?.statuses);
      case "type":
        return named(options?.types);
      case "priority":
        return named(options?.priorities);
      case "team":
        return named(teams);
      case "status_group":
        return Object.entries(STATUS_GROUPS).map(([value, { label }]) => ({
          value,
          label,
        }));
      case "link_stage":
        return Object.entries(STAGES).map(([value, { label }]) => ({
          value,
          label,
        }));
      case "time_state":
        return Object.entries(TIME_STATES).map(([value, { label }]) => ({
          value,
          label,
        }));
      case "assignees":
      case "followers":
        return (people ?? []).map(({ id, full_name }) => ({
          value: id,
          label: full_name,
        }));
      case "tags":
        return (tags ?? []).map((tag) => ({ value: tag, label: tag }));
      default:
        if (kind === "yes_no") {
          return [
            { value: "true", label: "Yes" },
            { value: "false", label: "No" },
          ];
        }
        return own.map((option) => ({ value: option, label: option }));
    }
  };
}
