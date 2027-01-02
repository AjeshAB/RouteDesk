import type { ReactNode } from "react";

interface SideSectionProps {
  title: string;
  /** A small button on the right of the title, such as "Change". */
  actions?: ReactNode;
  children: ReactNode;
}

/**
 * One part of a side column, under a small title. Several stand in one
 * `SideCard`, divided by lines, instead of each in a box of its own.
 */
export function SideSection({ title, actions, children }: SideSectionProps) {
  return (
    <section className="flex min-w-0 flex-col gap-2.5 py-4 first:pt-0 last:pb-0">
      <header className="flex min-h-8 items-center justify-between gap-2">
        <h2 className="text-ink-muted text-xs font-semibold tracking-wide uppercase">
          {title}
        </h2>
        {actions && <div className="flex flex-wrap gap-1">{actions}</div>}
      </header>
      {children}
    </section>
  );
}
