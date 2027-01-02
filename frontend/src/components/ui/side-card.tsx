import type { ReactNode } from "react";

/**
 * One box for the side column of a record, holding several `SideSection`s
 * with lines between them. Lighter than a stack of separate panels.
 */
export function SideCard({
  label,
  children,
}: {
  /** Names the column for screen readers, such as "About this ticket". */
  label: string;
  children: ReactNode;
}) {
  return (
    <aside
      aria-label={label}
      className="rounded-panel border-line bg-panel divide-line flex min-w-0 flex-col divide-y border p-4"
    >
      {children}
    </aside>
  );
}
