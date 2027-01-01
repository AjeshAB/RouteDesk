"use client";

import { FactList } from "@/components/ui/fact-list";
import { Panel } from "@/components/ui/panel";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { Details, RecordKind } from "@/lib/api/generated";

import { countFilled } from "./count-filled";
import { formatValue } from "./format-value";
import { isFilled } from "./is-filled";
import { useRecordFields } from "./use-record-fields";

/** The optional details of a record that are filled in, by heading. */
export function DetailsView({
  record,
  details,
  hiddenKeys,
}: {
  record: RecordKind;
  details: Details;
  /** Keys of fields that this one record is not asked for. */
  hiddenKeys?: string[];
}) {
  const isStaff = useCurrentUser().portal === "operations";
  const groups = useRecordFields(record, hiddenKeys);
  const fields = groups.flatMap((group) => group.fields);
  const filled = countFilled(fields, details);
  const missing = fields.filter(
    (field) => field.rule.required_from && !isFilled(field, details),
  );
  if (fields.length === 0 || (filled === 0 && !isStaff)) return null;

  return (
    <Panel
      title="More details"
      // Customers cannot fill anything in, so gaps would only puzzle them.
      description={
        isStaff ? `${filled} of ${fields.length} filled in.` : undefined
      }
    >
      {isStaff && missing.length > 0 && (
        <p className="text-warn">
          Still needed: {missing.map((field) => field.label).join(", ")}.
        </p>
      )}
      {groups
        .filter((group) => countFilled(group.fields, details) > 0)
        .map((group) => (
          <div key={group.key} className="border-line border-t pt-4">
            <h3 className="mb-3 font-semibold">{group.label}</h3>
            <FactList
              facts={group.fields.map((field) => ({
                label: field.label,
                value: formatValue(field, details[field.key]),
              }))}
            />
          </div>
        ))}
    </Panel>
  );
}
