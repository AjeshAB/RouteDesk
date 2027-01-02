import type { ReactNode } from "react";

/** A label and what it says about the record. */
export interface Property {
  label: string;
  value: ReactNode;
}

/**
 * Facts about a record as rows, the label on the left and the value on the
 * right, for a narrow side column. Leaves out those without a value.
 *
 * Takes less room than `FactList`, which stacks each label above its value.
 */
export function PropertyList({ properties }: { properties: Property[] }) {
  const known = properties.filter(
    ({ value }) => value !== null && value !== undefined && value !== "",
  );
  if (known.length === 0) return null;
  return (
    <dl className="grid grid-cols-[minmax(6rem,auto)_minmax(0,1fr)] items-baseline gap-x-4 gap-y-2.5">
      {known.map(({ label, value }) => (
        <div key={label} className="contents">
          <dt className="text-ink-muted text-sm">{label}</dt>
          <dd className="min-w-0 font-medium break-words">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
