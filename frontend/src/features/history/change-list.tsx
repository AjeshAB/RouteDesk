import type { FieldChange } from "./describe-change";

/** The fields that changed, each with its old and new value. */
export function ChangeList({ changes }: { changes: FieldChange[] }) {
  return (
    <ul className="text-ink-soft text-sm">
      {changes.map((change) => (
        <li key={change.label} className="break-words">
          {change.label}: {change.from && `${change.from} → `}
          {change.to}
        </li>
      ))}
    </ul>
  );
}
