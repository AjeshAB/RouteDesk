import { Sparkles } from "lucide-react";

import type { ReadQuery } from "./read-query";
import { SEARCH_KINDS } from "./search-kinds";
import { stateLabel } from "./state-label";

const PILL =
  "bg-brand-soft text-brand-dark rounded-full px-2 py-0.5 text-sm font-semibold";

/**
 * What the search understood of a phrase, such as "Links, Down, Mysuru", so
 * that people can see why they get what they get and put it right.
 */
export function QueryReading({ read }: { read: ReadQuery }) {
  if (!read.isPhrase) return null;
  return (
    <p className="fade-in text-ink-muted flex flex-wrap items-center gap-1.5 px-3 text-sm">
      <Sparkles size={16} aria-hidden className="text-brand" />
      <span>Looking for</span>
      {read.state && <span className={PILL}>{stateLabel(read.state)}</span>}
      {read.kind && (
        <span className={PILL}>
          {SEARCH_KINDS[read.kind].label.toLowerCase()}
        </span>
      )}
      {read.text && (
        <>
          <span>matching</span>
          <span className={PILL}>“{read.text}”</span>
        </>
      )}
    </p>
  );
}
