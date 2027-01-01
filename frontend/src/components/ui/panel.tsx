import type { ReactNode } from "react";

import { classNames } from "@/lib/class-names";

interface PanelProps {
  title?: string;
  description?: string;
  /** Buttons on the right of the title. */
  actions?: ReactNode;
  className?: string;
  children: ReactNode;
}

/** A white rounded box, the basic surface of every page. */
export function Panel({
  title,
  description,
  actions,
  className,
  children,
}: PanelProps) {
  return (
    <section
      className={classNames(
        "rounded-panel border-line bg-panel flex min-w-0 flex-col gap-4 border p-5",
        className,
      )}
    >
      {title && (
        <header className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold">{title}</h2>
            {description && <p className="text-ink-muted">{description}</p>}
          </div>
          {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
        </header>
      )}
      {children}
    </section>
  );
}
