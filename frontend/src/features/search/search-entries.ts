import type { LucideIcon } from "lucide-react";

import { pageName, type NavigationArea } from "@/components/layout/navigation";
import type {
  Portal,
  SearchGroup,
  SearchHit,
  SearchKind,
} from "@/lib/api/generated";

import { SEARCH_KINDS } from "./search-kinds";
import { targetPath } from "./target-path";

/** One line that can be chosen with the arrow keys. */
export type SearchEntry = { key: string } & (
  | { type: "page"; label: string; href: string }
  | { type: "hit"; kind: SearchKind; hit: SearchHit; href: string }
  | { type: "more"; kind: SearchKind; total: number }
);

/** Lines under one heading. */
export interface SearchSection {
  key: string;
  label: string;
  icon?: LucideIcon;
  entries: SearchEntry[];
}

/**
 * The pages of the menu whose names, together with their area, have every word
 * of the search. So "settings" finds all settings.
 */
function pageSection(menu: NavigationArea[], text: string): SearchSection {
  const words = text.toLowerCase().split(/\s+/);
  const pages = menu
    .flatMap((area) =>
      area.items.map((item) => ({
        label: pageName(area, item),
        href: item.href,
      })),
    )
    .filter(({ label }) =>
      words.every((word) => label.toLowerCase().includes(word)),
    );
  return {
    key: "pages",
    label: "Pages",
    entries: pages.map(({ label, href }) => ({
      key: href,
      type: "page",
      label,
      href,
    })),
  };
}

/**
 * Puts pages and matches in the order they are shown. Each kind with more
 * matches than fit ends with a line that shows all of them.
 */
export function searchSections(
  portal: Portal,
  menu: NavigationArea[],
  text: string,
  groups: SearchGroup[],
  only: SearchKind | null,
): SearchSection[] {
  const sections = groups.map(({ kind, total, hits }): SearchSection => {
    const entries: SearchEntry[] = hits.map((hit) => ({
      key: `${kind}-${hit.id}`,
      type: "hit",
      kind,
      hit,
      href: targetPath(portal, hit.target),
    }));
    if (!only && total > hits.length) {
      entries.push({ key: `${kind}-more`, type: "more", kind, total });
    }
    return { key: kind, ...SEARCH_KINDS[kind], entries };
  });
  const pages = only ? [] : [pageSection(menu, text)];
  return [...pages, ...sections].filter(
    (section) => section.entries.length > 0,
  );
}
