import { Fragment } from "react";

import { TextLink } from "./text-link";

/** A record above the current one. */
export interface TrailStep {
  label: string;
  /** Leave out for people who cannot open it. */
  href?: string;
}

/** The way back up, from the outermost record to the one just above. */
export function Trail({ steps }: { steps: TrailStep[] }) {
  if (steps.length === 0) return null;
  return (
    <nav aria-label="Belongs to" className="flex flex-wrap gap-x-2">
      {steps.map(({ label, href }, index) => (
        <Fragment key={index}>
          {index > 0 && (
            <span aria-hidden className="text-ink-muted">
              /
            </span>
          )}
          {href ? (
            <TextLink href={href}>{label}</TextLink>
          ) : (
            <span className="text-ink-muted">{label}</span>
          )}
        </Fragment>
      ))}
    </nav>
  );
}
