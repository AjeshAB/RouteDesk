import type { ReactNode } from "react";

/** A label and what it says about the record. */
export interface Fact {
  label: string;
  value: ReactNode;
}

/** Facts about a record, side by side. Leaves out those without a value. */
export function FactList({
  facts,
  isNarrow = false,
}: {
  facts: Fact[];
  /** For a side column, where the facts stand below each other. */
  isNarrow?: boolean;
}) {
  const known = facts.filter(
    ({ value }) => value !== null && value !== undefined && value !== "",
  );
  if (known.length === 0) return null;
  return (
    <dl
      className={`grid gap-x-6 gap-y-4 ${isNarrow ? "" : "sm:grid-cols-2 xl:grid-cols-3"}`}
    >
      {known.map(({ label, value }) => (
        <div key={label} className="min-w-0">
          <dt className="text-ink-muted text-sm">{label}</dt>
          <dd className="font-medium break-words whitespace-pre-line">
            {value}
          </dd>
        </div>
      ))}
    </dl>
  );
}
