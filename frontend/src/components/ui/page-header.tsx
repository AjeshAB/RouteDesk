import type { ReactNode } from "react";

interface PageHeaderProps {
  title: string;
  description?: string;
  /** Main buttons of the page. */
  actions?: ReactNode;
}

/** Title of a page, with its main buttons on the right. */
export function PageHeader({ title, description, actions }: PageHeaderProps) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-3 px-1 pt-2">
      <div>
        <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
        {description && <p className="text-ink-muted mt-1">{description}</p>}
      </div>
      {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
    </div>
  );
}
