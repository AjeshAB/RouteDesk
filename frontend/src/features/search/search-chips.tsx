import { Layers } from "lucide-react";

import type { SearchKind } from "@/lib/api/generated";

import type { KindChip } from "./chip-kinds";
import { SEARCH_KINDS } from "./search-kinds";

const CHIP =
  "text-ink-soft border-line hover:bg-well aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand-dark flex min-h-9 shrink-0 items-center gap-1.5 rounded-full border px-3 text-sm font-medium transition-colors";

/**
 * Chips above the results that narrow them to one kind, such as links or
 * locations. Each says how many matches it has, once something was searched.
 */
export function SearchChips({
  chips,
  chosen,
  onChoose,
}: {
  chips: KindChip[];
  chosen: SearchKind | null;
  onChoose: (kind: SearchKind | null) => void;
}) {
  return (
    <div
      role="group"
      aria-label="Search only"
      // Scrolls sideways on phones rather than taking several rows.
      className="-mx-1 flex gap-2 overflow-x-auto px-1 py-1"
    >
      <button
        type="button"
        aria-pressed={chosen === null}
        onClick={() => onChoose(null)}
        className={CHIP}
      >
        <Layers size={16} aria-hidden />
        All
      </button>
      {chips.map(({ kind, total }) => {
        const { label, icon: Icon } = SEARCH_KINDS[kind];
        return (
          <button
            key={kind}
            type="button"
            aria-pressed={chosen === kind}
            onClick={() => onChoose(chosen === kind ? null : kind)}
            className={CHIP}
          >
            <Icon size={16} aria-hidden />
            {label}
            {total !== undefined && (
              <span className="bg-well text-ink-muted rounded-full px-1.5 text-xs font-semibold">
                {total}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
