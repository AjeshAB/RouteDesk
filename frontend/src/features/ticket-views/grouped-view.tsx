"use client";

import { ArrowRight } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import type {
  TicketCondition,
  TicketField,
  TicketQuery,
} from "@/lib/api/generated";

import { groupLabel } from "./group-label";
import { sortGroups } from "./sort-groups";
import { TicketTable } from "./ticket-table";
import { useFieldChoices } from "./use-field-choices";
import { useTicketGroups } from "./use-ticket-groups";

interface GroupedViewProps {
  query: TicketQuery;
  fields: TicketField[];
  columns: string[];
  groupBy: TicketField;
  /** Shows one group on its own, as a filter. */
  onOpen: (condition: Required<TicketCondition>) => void;
}

/** The filter that only the tickets of one group meet. */
function conditionFor(
  field: TicketField,
  value: string,
): Required<TicketCondition> {
  const base = { field: field.key, values: [] };
  if (field.kind === "yes_no") {
    return { ...base, operator: value === "true" ? "is_yes" : "is_no" };
  }
  if (!value) return { ...base, operator: "is_empty" };
  const operator = field.kind === "choice" ? "is_any_of" : "is";
  return { field: field.key, operator, values: [value] };
}

/** Tickets under a heading for each value of a field, with how many there are. */
export function GroupedView({
  query,
  fields,
  columns,
  groupBy,
  onOpen,
}: GroupedViewProps) {
  const groups = useTicketGroups({ query, group_by: groupBy.key });
  const choices = useFieldChoices()(groupBy);
  if (!groups.data) {
    return groups.error ? <ErrorAlert error={groups.error} /> : <Loading />;
  }
  return (
    <>
      <ErrorAlert error={groups.error} />
      {groups.data.length === 0 && (
        <p className="text-ink-muted py-8 text-center">No tickets match.</p>
      )}
      {sortGroups(groups.data, choices).map(({ value, total, tickets }) => {
        const label = groupLabel(groupBy, value ?? "", choices, tickets);
        return (
          <details key={value ?? ""} open className="border-line border-t pt-3">
            <summary className="rounded-control min-h-9 px-1 text-lg font-semibold">
              {label} <Badge>{total}</Badge>
            </summary>
            <TicketTable
              caption={label}
              tickets={tickets}
              fields={fields}
              columns={columns}
            />
            {total > tickets.length && (
              <Button
                icon={ArrowRight}
                className="mt-2"
                onClick={() => onOpen(conditionFor(groupBy, value ?? ""))}
              >
                Show all {total}
              </Button>
            )}
          </details>
        );
      })}
    </>
  );
}
