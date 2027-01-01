"use client";

import { ChevronDown } from "lucide-react";

import { Panel } from "@/components/ui/panel";
import type { Details, RecordKind } from "@/lib/api/generated";

import { countFilled } from "./count-filled";
import { DetailInput } from "./detail-input";
import { useRecordFields } from "./use-record-fields";

interface DetailsFormProps {
  record: RecordKind;
  value: Details;
  /** Keys of fields that this one record is not asked for. */
  hiddenKeys?: string[];
  /** Messages by field key. */
  errors?: Record<string, string>;
  onChange: (details: Details) => void;
}

/**
 * Inputs for every optional detail of a record, folded up by heading.
 *
 * The list comes from the backend, so a field that is added there or on the
 * settings page appears here by itself.
 */
export function DetailsForm({
  record,
  value,
  hiddenKeys,
  errors = {},
  onChange,
}: DetailsFormProps) {
  const groups = useRecordFields(record, hiddenKeys);

  function change(key: string, next: unknown) {
    const details = { ...value, [key]: next };
    // Only what is filled in gets stored.
    if (next === "" || next === null || next === undefined) delete details[key];
    onChange(details);
  }

  return (
    <Panel
      title="More details"
      description="Fill in what you know and add the rest later. Only fields marked as required are needed."
    >
      <div>
        {groups.map((group) => {
          const needsAttention = group.fields.some(
            (field) =>
              errors[field.key] || field.rule.required_from === "start",
          );
          return (
            <details
              key={group.key}
              // Opens by itself if something inside is wrong or has to be filled in.
              open={needsAttention || undefined}
              className="group border-line border-t last:border-b"
            >
              <summary className="flex min-h-12 items-center gap-3 font-medium">
                <ChevronDown
                  size={18}
                  aria-hidden
                  className="text-ink-muted shrink-0 -rotate-90 transition-transform group-open:rotate-0"
                />
                <span className="flex-1">{group.label}</span>
                <span className="text-ink-muted text-sm font-normal">
                  {countFilled(group.fields, value)} of {group.fields.length}{" "}
                  filled in
                </span>
              </summary>
              <div className="grid gap-4 pt-2 pb-5 md:grid-cols-2">
                {group.fields.map((field) => (
                  <DetailInput
                    key={field.key}
                    field={field}
                    value={value[field.key]}
                    error={errors[field.key]}
                    onChange={(next) => change(field.key, next)}
                  />
                ))}
              </div>
            </details>
          );
        })}
      </div>
    </Panel>
  );
}
