import {
  Clock,
  LayoutDashboard,
  LayoutList,
  Sparkles,
  type LucideIcon,
} from "lucide-react";
import Link from "next/link";
import { useEffect, useRef } from "react";

import type { SearchKind } from "@/lib/api/generated";

import { HitSummary } from "./hit-summary";
import type { SearchEntry, SearchSection } from "./search-entries";
import { SEARCH_KINDS } from "./search-kinds";
import { WatchedSummary } from "./watched-summary";

const ROW =
  "group rounded-control aria-selected:bg-brand-soft aria-selected:text-brand-dark flex min-h-11 w-full items-center gap-3 px-3 py-2 text-left transition-colors";

const TILE =
  "bg-well text-ink-muted group-aria-selected:bg-panel group-aria-selected:text-brand flex size-8 shrink-0 items-center justify-center rounded-[10px]";

/** Lines after this many rise together, so long lists do not keep anyone waiting. */
const STAGGERED = 10;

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
  onAsk: (text: string) => void;
}

/** The small picture in front of a line. */
function iconOf(entry: SearchEntry, section: string): LucideIcon {
  switch (entry.type) {
    case "page":
      return LayoutDashboard;
    case "hit":
      return SEARCH_KINDS[entry.kind].icon;
    case "watched":
      return SEARCH_KINDS.link.icon;
    case "more":
      return LayoutList;
    case "ask":
      return section === "recent" ? Clock : Sparkles;
  }
}

/**
 * The matches under their headings. Lines rise into place one after the
 * other, and the chosen one shows that Enter opens it.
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
  onAsk,
}: SearchResultsProps) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    ref.current
      ?.querySelector('[aria-selected="true"]')
      ?.scrollIntoView({ block: "nearest" });
  }, [activeKey]);

  const positions = new Map(
    sections
      .flatMap((section) => section.entries)
      .map((entry, index) => [entry.key, index]),
  );
  const line = (entry: SearchEntry, section: string) => {
    const Icon = iconOf(entry, section);
    const isActive = entry.key === activeKey;
    const shared = {
      id: `${id}-${entry.key}`,
      role: "option",
      tabIndex: -1,
      "aria-selected": isActive,
      className: `${ROW} result-rise`,
      style: {
        animationDelay: `${Math.min(positions.get(entry.key) ?? 0, STAGGERED) * 25}ms`,
      },
      // Not "enter", which also fires when lines move under a resting mouse.
      onMouseMove: () => onActivate(entry.key),
    };
    const content = (
      <>
        <span aria-hidden className={TILE}>
          <Icon size={16} />
        </span>
        {entry.type === "page" && (
          <span className="flex-1 font-medium">{entry.label}</span>
        )}
        {entry.type === "hit" && (
          <HitSummary kind={entry.kind} hit={entry.hit} search={search} />
        )}
        {entry.type === "watched" && (
          <WatchedSummary link={entry.link} search={search} />
        )}
        {entry.type === "more" && (
          <span className="flex-1">Show all {entry.total}</span>
        )}
        {entry.type === "ask" && <span className="flex-1">{entry.text}</span>}
        <kbd
          aria-hidden
          className={`border-line hidden rounded-md border px-1.5 font-sans text-xs sm:inline ${isActive ? "" : "invisible"}`}
        >
          ↵
        </kbd>
      </>
    );
    if (entry.type === "more" || entry.type === "ask") {
      return (
        <button
          key={entry.key}
          type="button"
          {...shared}
          onClick={() =>
            entry.type === "more" ? onShowKind(entry.kind) : onAsk(entry.text)
          }
        >
          {content}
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
        {content}
      </Link>
    );
  };

  return (
    <div ref={ref} id={id} role="listbox" aria-label="Results">
      {sections.map(({ key, label, icon: Icon, entries }) => (
        <div key={key} role="group" aria-label={label} className="mb-3">
          <p
            aria-hidden
            className="text-ink-muted flex items-center gap-2 px-3 py-1 text-xs font-semibold tracking-wide uppercase"
          >
            {Icon && <Icon size={14} />}
            {label}
          </p>
          {entries.map((entry) => line(entry, key))}
        </div>
      ))}
    </div>
  );
}
