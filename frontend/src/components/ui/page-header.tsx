import type { ReactNode } from "react";

import { Trail, type TrailStep } from "./trail";

interface PageHeaderProps {
  title: string;
  description?: string;
  /** The records above this one, such as the project of a location. */
  trail?: TrailStep[];
  /** Main buttons of the page. */
  actions?: ReactNode;
}

/** Title of a page, with its main buttons on the right. */
export function PageHeader({
  title,
  description,
  trail = [],
  actions,
}: PageHeaderProps) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 px-1 pt-1">
      <div>
        <Trail steps={trail} />
        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
        {description && <p className="text-ink-muted">{description}</p>}
      </div>
      {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
    </div>
  );
}
