import type { ReactNode } from "react";

interface StatTileProps {
  label: string;
  value: ReactNode;
  /** A short line below, such as what it is compared with. */
  note?: ReactNode;
}

/** One figure with its name. */
export function StatTile({ label, value, note }: StatTileProps) {
  return (
    <div className="bg-well rounded-control min-w-0 px-4 py-3">
      <dt className="text-ink-muted text-sm">{label}</dt>
      <dd>
        <span className="text-2xl font-semibold tracking-tight [font-variant-numeric:normal]">
          {value}
        </span>
        {note && <span className="text-ink-muted block text-sm">{note}</span>}
      </dd>
    </div>
  );
}
