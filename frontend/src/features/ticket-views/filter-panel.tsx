"use client";

import { Plus, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Select } from "@/components/ui/select";
import type {
  TicketCondition,
  TicketField,
  TicketOperator,
} from "@/lib/api/generated";

import { FilterValue } from "./filter-value";
import { operatorsFor, startCondition } from "./operators";

interface FilterPanelProps {
  fields: TicketField[];
  value: Required<TicketCondition>[];
  /** What it means that there is no filter. */
  emptyMessage?: string;
  /** Offers "me" and "my teams", which only mean something in a list. */
  hasReader?: boolean;
  onChange: (conditions: Required<TicketCondition>[]) => void;
}

/** Puts filters together from any field. A ticket has to meet all of them. */
export function FilterPanel({
  fields,
  value,
  emptyMessage = "No filters. All tickets are shown.",
  hasReader = true,
  onChange,
}: FilterPanelProps) {
  const replace = (index: number, condition: Required<TicketCondition>) =>
    onChange(value.map((item, at) => (at === index ? condition : item)));
  return (
    <div className="rounded-control bg-well flex flex-col gap-3 p-4">
      {value.length === 0 && <p className="text-ink-muted">{emptyMessage}</p>}
      <ul className="flex flex-col gap-3">
        {value.map((condition, index) => {
          const field = fields.find(({ key }) => key === condition.field);
          return (
            <li
              // Filters have no id, and the same one can be there twice.
              key={index}
              className="grid items-center gap-2 sm:grid-cols-[1fr_1fr_1.5fr_auto]"
            >
              <Select
                aria-label={`Field of filter ${index + 1}`}
                value={condition.field}
                onChange={(name) => {
                  const next = fields.find(({ key }) => key === name);
                  if (next) replace(index, startCondition(next));
                }}
                options={[
                  ...(field
                    ? []
                    : [{ value: condition.field, label: "A hidden field" }]),
                  ...fields.map(({ key, label }) => ({ value: key, label })),
                ]}
              />
              {field && (
                <>
                  <Select
                    aria-label={`Comparison of filter ${index + 1}`}
                    value={condition.operator}
                    onChange={(operator) =>
                      replace(index, {
                        ...condition,
                        operator: operator as TicketOperator,
                        // The values of two lists mean the same.
                        values: field.kind === "choice" ? condition.values : [],
                      })
                    }
                    options={operatorsFor(field.kind).map(
                      ({ operator, label }) => ({ value: operator, label }),
                    )}
                  />
                  <div className="min-w-0">
                    <FilterValue
                      field={field}
                      condition={condition}
                      hasReader={hasReader}
                      onChange={(values) =>
                        replace(index, { ...condition, values })
                      }
                    />
                  </div>
                </>
              )}
              <Button
                look="quiet"
                aria-label={`Remove filter ${index + 1}`}
                className="col-start-1 justify-self-start px-3 sm:col-start-4"
                onClick={() => onChange(value.filter((_, at) => at !== index))}
              >
                <X size={18} aria-hidden />
              </Button>
            </li>
          );
        })}
      </ul>
      <div className="flex flex-wrap gap-2">
        <Button
          onClick={() =>
            onChange([...value, ...fields.slice(0, 1).map(startCondition)])
          }
          disabled={fields.length === 0}
        >
          <Plus size={18} aria-hidden />
          Add filter
        </Button>
        {value.length > 0 && (
          <Button look="quiet" onClick={() => onChange([])}>
            Remove all
          </Button>
        )}
      </div>
    </div>
  );
}
