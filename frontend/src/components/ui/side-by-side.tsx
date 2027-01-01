import type { ReactNode } from "react";

/** Puts two panels next to each other where there is room for both. */
export function SideBySide({ children }: { children: ReactNode }) {
  return (
    // A panel that is left out gives its space to the other.
    <div className="grid items-start gap-3 xl:auto-cols-fr xl:grid-flow-col">
      {children}
    </div>
  );
}
