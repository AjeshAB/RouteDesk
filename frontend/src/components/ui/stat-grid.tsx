import type { ReactNode } from "react";

/** Written out in full, so that Tailwind finds each class. */
const WIDE_COLUMNS = {
  4: "xl:grid-cols-4",
  5: "xl:grid-cols-5",
} as const;

interface StatGridProps {
  /** How many tiles stand in a row on wide screens. Two on narrow ones. */
  columns: keyof typeof WIDE_COLUMNS;
  /** The `StatTile`s. */
  children: ReactNode;
}

/** A row of figures, each in its own box, at the top of a dashboard. */
export function StatGrid({ columns, children }: StatGridProps) {
  return (
    <dl
      className={`[&>div]:border-line [&>div]:bg-panel [&>div]:rounded-panel grid grid-cols-2 gap-3 [&>div]:border ${WIDE_COLUMNS[columns]}`}
    >
      {children}
    </dl>
  );
}
