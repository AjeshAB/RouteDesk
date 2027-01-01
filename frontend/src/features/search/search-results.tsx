import Link from "next/link";
import { useEffect, useRef } from "react";

import type { SearchKind } from "@/lib/api/generated";

import { HitSummary } from "./hit-summary";
import type { SearchEntry, SearchSection } from "./search-entries";

const ROW =
  "rounded-control aria-selected:bg-brand-soft aria-selected:text-brand-dark flex min-h-11 w-full items-center gap-3 px-3 py-2 text-left";

interface SearchResultsProps {
  /** Id of the list, and the start of the ids of its lines. */
  id: string;
  sections: SearchSection[];
  search: string;
  /** Key of the line that Enter opens. */
  activeKey: string | undefined;
  onActivate: (key: string) => void;
  onOpen: () => void;
  onShowKind: (kind: SearchKind) => void;
}

/**
 * The matches under their headings.
 *
 * The keyboard stays in the search box, which names the active line, so the
 * lines themselves are not stops for the Tab key.
 */
export function SearchResults({
  id,
  sections,
  search,
  activeKey,
  onActivate,
  onOpen,
  onShowKind,
}: SearchResultsProps) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    ref.current
      ?.querySelector('[aria-selected="true"]')
      ?.scrollIntoView({ block: "nearest" });
  }, [activeKey]);

  const line = (entry: SearchEntry) => {
    const shared = {
      id: `${id}-${entry.key}`,
      role: "option",
      tabIndex: -1,
      "aria-selected": entry.key === activeKey,
      className: ROW,
      // Not "enter", which also fires when lines move under a resting mouse.
      onMouseMove: () => onActivate(entry.key),
    };
    if (entry.type === "more") {
      return (
        <button
          key={entry.key}
          type="button"
          {...shared}
          onClick={() => onShowKind(entry.kind)}
        >
          Show all {entry.total}
        </button>
      );
    }
    return (
      <Link
        key={entry.key}
        href={entry.href}
        prefetch={false}
        {...shared}
        onClick={onOpen}
      >
        {entry.type === "page" ? (
          <span className="font-medium">{entry.label}</span>
        ) : (
          <HitSummary kind={entry.kind} hit={entry.hit} search={search} />
        )}
      </Link>
    );
  };

  return (
    <div ref={ref} id={id} role="listbox" aria-label="Results">
      {sections.map(({ key, label, icon: Icon, entries }) => (
        <div key={key} role="group" aria-label={label} className="mb-3">
          <p
            aria-hidden
            className="text-ink-muted flex items-center gap-2 px-3 py-1 text-sm font-semibold"
          >
            {Icon && <Icon size={16} />}
            {label}
          </p>
          {entries.map(line)}
        </div>
      ))}
    </div>
  );
}
